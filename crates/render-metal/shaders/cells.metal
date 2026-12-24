// The shaders of a frame: rectangles, the backgrounds of a grid's cells,
// glyphs, of coverage or of their own colors, read from the atlas a pixel a
// pixel, the lines that decorate text, of their patterns, and the
// interface's shapes, of rounded corners, borders and shadows. Every shape is an instance of a quad, whose four corners come from
// the vertex's index, drawn as a strip; and pictures, of textures of their
// own, drawn once and then scaled.
//
// Colors are sRGB's encoded components, premultiplied by their opacity, and
// the drawable's format keeps them encoded: blending mixes them as they are.
// A glyph's coverage can take the weight of macOS's text, which thins dark
// text on a light background where blending alone would not. A drawable
// that is not opaque lets what is behind the window show through.

#include <metal_stdlib>
using namespace metal;

// The target's size, in pixels, and where its top left corner is in the
// frame: the frame's own for a drawable, a group's corner for the texture
// that a group of drawings is drawn into, apart.
struct Viewport {
    float2 size;
    float2 origin;
};

// A grid's top left corner and a cell's size, in pixels, and its columns.
struct Grid {
    float2 origin;
    float2 cell;
    uint columns;
};

// A rectangle of one color.
struct Rect {
    float2 position;
    float2 size;
    float4 color;
};

// A glyph: where it goes and its size, in pixels; where its pixels are in
// the atlas; which atlas, 0 for coverage's and 1 for colors'; whether its
// coverage takes the weight of the system's text, 1, or stays as drawn, 0;
// the color that fills a glyph of coverage.
struct Glyph {
    float2 position;
    float2 size;
    uint2 atlas;
    uint texture;
    uint weight;
    float4 color;
};

struct Fragment {
    float4 position [[position]];
    float4 color [[flat]];
    uint2 atlas [[flat]];
    uint texture [[flat]];
    // The exponent of a glyph's coverage: 1 for its coverage as drawn.
    float exponent [[flat]];
    // The pixel within the glyph, at its centre.
    float2 local;
};

// The corner of a quad's strip: 0 top left, 1 top right, 2 bottom left, 3
// bottom right.
static float2 corner(uint vertex_id) {
    return float2(vertex_id & 1, vertex_id >> 1);
}

static float4 clip_space(float2 pixel, Viewport viewport) {
    float2 at = (pixel - viewport.origin) / viewport.size;
    return float4(at.x * 2.0 - 1.0, 1.0 - at.y * 2.0, 0.0, 1.0);
}

vertex Fragment rect_vertex(uint vertex_id [[vertex_id]],
                            uint instance [[instance_id]],
                            constant Rect *rects [[buffer(0)]],
                            constant Viewport &viewport [[buffer(1)]]) {
    Rect rect = rects[instance];
    Fragment out;
    out.position = clip_space(rect.position + corner(vertex_id) * rect.size, viewport);
    out.color = rect.color;
    out.atlas = uint2(0);
    out.texture = 0;
    out.exponent = 1.0;
    out.local = float2(0);
    return out;
}

vertex Fragment background_vertex(uint vertex_id [[vertex_id]],
                                  uint instance [[instance_id]],
                                  constant float4 *colors [[buffer(0)]],
                                  constant Viewport &viewport [[buffer(1)]],
                                  constant Grid &grid [[buffer(2)]]) {
    float2 cell = float2(instance % grid.columns, instance / grid.columns);
    Fragment out;
    out.position = clip_space(grid.origin + (cell + corner(vertex_id)) * grid.cell, viewport);
    out.color = colors[instance];
    out.atlas = uint2(0);
    out.texture = 0;
    out.exponent = 1.0;
    out.local = float2(0);
    return out;
}

fragment float4 solid_fragment(Fragment in [[stage_in]]) {
    return in.color;
}

// The exponent of the coverage of a glyph of `color`, premultiplied, that
// gives its text the weight of the system's: 2 less the luminance of its
// color, as macOS thins dark text on a light background, and leaves light
// text on a dark one nearly as drawn, which blending the encoded
// components alone does not.
static float weight_exponent(float4 color) {
    if (color.a <= 0.0) {
        return 1.0;
    }
    float3 encoded = color.rgb / color.a;
    float3 linear = select(pow((encoded + 0.055) / 1.055, 2.4), encoded / 12.92,
                           encoded <= 0.04045);
    return 2.0 - dot(linear, float3(0.2126, 0.7152, 0.0722));
}

vertex Fragment glyph_vertex(uint vertex_id [[vertex_id]],
                             uint instance [[instance_id]],
                             constant Glyph *glyphs [[buffer(0)]],
                             constant Viewport &viewport [[buffer(1)]]) {
    Glyph glyph = glyphs[instance];
    float2 local = corner(vertex_id) * glyph.size;
    Fragment out;
    out.position = clip_space(glyph.position + local, viewport);
    out.color = glyph.color;
    out.atlas = glyph.atlas;
    out.texture = glyph.texture;
    out.exponent = glyph.weight == 1 && glyph.texture == 0 ? weight_exponent(glyph.color) : 1.0;
    out.local = local;
    return out;
}

// A glyph of coverage, filled with its color, which comes premultiplied; or
// of its own colors, premultiplied as the atlas holds them, of its color's
// opacity, as a fade gives it. The two kinds draw in one pass, each over
// those before it.
fragment float4 glyph_fragment(Fragment in [[stage_in]],
                               texture2d<float, access::read> coverage [[texture(0)]],
                               texture2d<float, access::read> colors [[texture(1)]]) {
    uint2 pixel = in.atlas + uint2(in.local);
    if (in.texture == 1) {
        return colors.read(pixel) * in.color.a;
    }
    float covered = coverage.read(pixel).r;
    if (in.exponent != 1.0) {
        covered = pow(covered, in.exponent);
    }
    return in.color * covered;
}

// A line across cells: the band of pixels that its pattern takes; its
// color; how it is drawn, as `LineStyle` numbers it from 0, single, double,
// curly, dotted and dashed; the thickness of its strokes; and the period of
// a wave and of dashes, a cell's width, from `origin`, the grid's left edge,
// so that a pattern goes on across the cells and the lines of a row.
struct Line {
    float2 position;
    float2 size;
    float4 color;
    uint style;
    float thickness;
    float period;
    float origin;
};

struct LineFragment {
    float4 position [[position]];
    float4 color [[flat]];
    uint style [[flat]];
    float thickness [[flat]];
    float period [[flat]];
    float origin [[flat]];
    float2 size [[flat]];
    // The pixel within the band, at its centre.
    float2 local;
};

vertex LineFragment line_vertex(uint vertex_id [[vertex_id]],
                                uint instance [[instance_id]],
                                constant Line *lines [[buffer(0)]],
                                constant Viewport &viewport [[buffer(1)]]) {
    Line line = lines[instance];
    float2 local = corner(vertex_id) * line.size;
    LineFragment out;
    out.position = clip_space(line.position + local, viewport);
    out.color = line.color;
    out.style = line.style;
    out.thickness = line.thickness;
    out.period = line.period;
    // Against the fragment's own place, which is the target's.
    out.origin = line.origin - viewport.origin.x;
    out.size = line.size;
    out.local = local;
    return out;
}

// How much of a pixel a line's pattern covers.
static float line_coverage(LineFragment in) {
    float t = max(in.thickness, 1.0);
    // The pixel's column from the grid's left edge, whole.
    float x = floor(in.position.x - in.origin);
    switch (in.style) {
        // Double: a stroke at the band's top and one at its bottom.
        case 1:
            return (in.local.y < t || in.local.y >= in.size.y - t) ? 1.0 : 0.0;
        // Curly: a wave a cell long, of the stroke's thickness, smoothed.
        case 2: {
            float amplitude = max((in.size.y - t) / 2.0, 0.0);
            float phase = 2.0 * M_PI_F * (in.position.x - in.origin) / in.period;
            float middle = in.size.y / 2.0 - amplitude * sin(phase);
            float slope = amplitude * 2.0 * M_PI_F / in.period * cos(phase);
            float distance = abs(in.local.y - middle) / sqrt(1.0 + slope * slope);
            return clamp(t / 2.0 + 0.5 - distance, 0.0, 1.0);
        }
        // Dotted: dots of the thickness, as far apart.
        case 3:
            return fmod(floor(x / t), 2.0) == 0.0 ? 1.0 : 0.0;
        // Dashed: a dash in the middle of each cell, of three fifths of it.
        case 4: {
            float within = fmod(x, in.period);
            float dash = round(in.period * 0.6);
            float start = floor((in.period - dash) / 2.0);
            return (within >= start && within < start + dash) ? 1.0 : 0.0;
        }
        default:
            return 1.0;
    }
}

fragment float4 line_fragment(LineFragment in [[stage_in]]) {
    return in.color * line_coverage(in);
}

// A shape of the interface: the quad that it covers; its outline's centre,
// half its size, and its corners' radius; its border's width, inside its
// edges; the deviation of its blur, for a shadow, or a negative one for the
// shape itself; what fills it, or its shadow; its border's color; and the
// arc of its inscribed ring that it draws instead, its start and its span in
// turns clockwise from the top, its thickness, and 1; or a check mark's
// thickness and 2; or the size of a pair of chevrons and 3, of a magnifying
// glass and 4, or of a search field's clear button and 5; or 0 for none.
struct Shape {
    float2 position;
    float2 size;
    float2 center;
    float2 extent;
    float radius;
    float border;
    float sigma;
    float padding;
    float4 fill;
    float4 border_color;
    float4 arc;
};

struct ShapeFragment {
    float4 position [[position]];
    float2 center [[flat]];
    float2 extent [[flat]];
    float radius [[flat]];
    float border [[flat]];
    float sigma [[flat]];
    float4 fill [[flat]];
    float4 border_color [[flat]];
    float4 arc [[flat]];
};

vertex ShapeFragment shape_vertex(uint vertex_id [[vertex_id]],
                                  uint instance [[instance_id]],
                                  constant Shape *shapes [[buffer(0)]],
                                  constant Viewport &viewport [[buffer(1)]]) {
    Shape shape = shapes[instance];
    ShapeFragment out;
    out.position = clip_space(shape.position + corner(vertex_id) * shape.size, viewport);
    // Against the fragment's own place, which is the target's.
    out.center = shape.center - viewport.origin;
    out.extent = shape.extent;
    out.radius = min(shape.radius, min(shape.extent.x, shape.extent.y));
    out.border = shape.border;
    out.sigma = shape.sigma;
    out.fill = shape.fill;
    out.border_color = shape.border_color;
    out.arc = shape.arc;
    return out;
}

// The distance from `p` to the outline of a rectangle of rounded corners
// about the origin, of half its size `extent`: negative inside.
static float rounded_box(float2 p, float2 extent, float radius) {
    float2 q = abs(p) - extent + radius;
    return length(max(q, 0.0)) + min(max(q.x, q.y), 0.0) - radius;
}

// The error function, within 5e-4: Abramowitz and Stegun's 7.1.27.
static float erf_approximation(float x) {
    float a = abs(x);
    float t = 1.0 + (0.278393 + (0.230389 + (0.000972 + 0.078108 * a) * a) * a) * a;
    t *= t;
    return sign(x) * (1.0 - 1.0 / (t * t));
}

// The part of a pixel at `p`, from a ring's centre, that an arc covers: its
// line, of `thickness`, inside the circle of `outer`, from `start` of the
// turn clockwise for `span` of it, the drawable's y going down; its ends
// cut across the line, smoothed as its sides are.
static float arc_coverage(float2 p, float outer, float4 arc) {
    float thickness = min(arc.z, outer);
    float middle = outer - thickness / 2.0;
    float across = clamp(thickness / 2.0 + 0.5 - abs(length(p) - middle), 0.0, 1.0);
    float span = arc.y;
    if (span >= 1.0) {
        return across;
    }
    float turns = fract(atan2(p.x, -p.y) / (2.0 * M_PI_F) + 1.0);
    float t = fract(turns - arc.x + 1.0);
    float inside = t <= span ? min(t, span - t) : -min(t - span, 1.0 - t);
    float along = clamp(inside * 2.0 * M_PI_F * middle + 0.5, 0.0, 1.0);
    return across * along;
}

// The distance from `p` to the segment from `a` to `b`.
static float segment_distance(float2 p, float2 a, float2 b) {
    float2 pa = p - a;
    float2 ba = b - a;
    float h = clamp(dot(pa, ba) / dot(ba, ba), 0.0, 1.0);
    return length(pa - ba * h);
}

// The part of a pixel at `p`, from a shape's centre, of half its size
// `extent`, that a check mark covers, as macOS 27's checkbox draws it: a
// line of `thickness` and round ends down from the left to its bottom and
// up to the right, at shares of the shape's size, the drawable's y going
// down.
static float check_coverage(float2 p, float2 extent, float thickness) {
    float2 size = extent * 2.0;
    float2 a = (float2(0.2652, 0.5181) - 0.5) * size;
    float2 b = (float2(0.4383, 0.7328) - 0.5) * size;
    float2 c = (float2(0.7355, 0.2771) - 0.5) * size;
    float distance = min(segment_distance(p, a, b), segment_distance(p, b, c));
    return clamp(thickness / 2.0 + 0.5 - distance, 0.0, 1.0);
}

// The part of a pixel at `p`, from a shape's centre, that a pair of
// chevrons covers, one up over one down, as macOS 27's pop-up button draws
// them, SF Symbols' bold chevron.up.chevron.down: lines of round ends, at
// shares of `size`, the size of the text that they go with, symmetric
// about the centre.
static float chevrons_coverage(float2 p, float size) {
    float2 folded = abs(p);
    float2 apex = float2(0.0, 0.4444) * size;
    float2 end = float2(0.2901, 0.1718) * size;
    float thickness = 0.1567 * size;
    float distance = segment_distance(folded, apex, end);
    return clamp(thickness / 2.0 + 0.5 - distance, 0.0, 1.0);
}

// The part of a pixel at `p`, from a shape's centre, that a magnifying glass
// covers, as macOS 27's search field draws it, SF Symbols' magnifyingglass
// of the medium weight: a ring up and to the left of the centre and a
// handle of round ends down to the right, at shares of `size`, the size of
// the text that it goes with.
static float magnifier_coverage(float2 p, float size) {
    float2 centre = float2(-0.0850, -0.0875) * size;
    float radius = 0.3467 * size;
    float ring = 0.1016 * size;
    float2 start = float2(0.1602, 0.1577) * size;
    float2 end = float2(0.4109, 0.4188) * size;
    float handle = 0.1398 * size;
    float around = clamp(ring / 2.0 + 0.5 - abs(length(p - centre) - radius), 0.0, 1.0);
    float along = clamp(handle / 2.0 + 0.5 - segment_distance(p, start, end), 0.0, 1.0);
    return max(around, along);
}

// The part of a pixel at `p`, from a shape's centre, that a search field's
// clear button covers, as macOS 27's draws it, SF Symbols'
// xmark.circle.fill of the medium weight: a disc, of a cross of round ends
// knocked out of it, at shares of `size`, the size of the text that it goes
// with.
static float clear_coverage(float2 p, float size) {
    float disc = clamp(0.5039 * size + 0.5 - length(p), 0.0, 1.0);
    float arm = 0.1648 * size;
    float apart = min(
        segment_distance(p, float2(-arm, -arm), float2(arm, arm)),
        segment_distance(p, float2(-arm, arm), float2(arm, -arm)));
    float cross_out = clamp(0.0938 * size / 2.0 + 0.5 - apart, 0.0, 1.0);
    return disc * (1.0 - cross_out);
}

// A halo covers a pixel outside a rounded box's outline as a shadow of
// `sigma` would, a Gaussian blur of its edge, and none inside it.
static float halo_coverage(float2 p, float2 extent, float radius, float sigma) {
    float distance = rounded_box(p, extent, radius);
    float blurred = sigma > 0.0
        ? 0.5 - 0.5 * erf_approximation(distance / (sigma * M_SQRT2_F))
        : 0.0;
    return blurred * clamp(0.5 + distance, 0.0, 1.0);
}

// A rim: a line of `rim.z` pixels along the inside of a rounded box's
// outline, of `line`'s color, whole where the outline faces up or down and
// of `rim.y` of it where it faces the sides, as light runs along a glass's
// edges; and a glow of `glow`'s color inward from the top and bottom edges,
// fading over `rim.x` pixels, under the line.
static float4 rim_color(float2 p, float2 extent, float radius, float4 rim, float4 line,
                        float4 glow) {
    float distance = rounded_box(p, extent, radius);
    float outer = clamp(0.5 - distance, 0.0, 1.0);
    float inner = clamp(0.5 - (distance + rim.z), 0.0, 1.0);
    // How much the outline faces up or down: along a corner's curve, its
    // normal's share; along a straight edge, 1 or 0.
    float2 q = abs(p) - extent + radius;
    float facing = (q.x > 0.0 && q.y > 0.0) ? normalize(q).y : (q.y >= q.x ? 1.0 : 0.0);
    float4 lit = line * (outer - inner) * mix(rim.y, 1.0, facing);
    float depth = extent.y - abs(p.y);
    float glowing = rim.x > 0.0 ? (1.0 - smoothstep(0.0, rim.x, depth)) * inner : 0.0;
    return lit + glow * glowing * (1.0 - lit.a);
}

// A shadow covers a pixel as a Gaussian blur of the outline's edge, the
// error function across its distance; a shape, the part of the pixel within
// its outline, filled to it, and its border over the fill, between its
// outline and the border's inner one, so that a border not opaque shows the
// fill under it, as CSS's `border-box` has it; a box's corners, the part
// of the pixel outside its outline.
fragment float4 shape_fragment(ShapeFragment in [[stage_in]]) {
    float2 p = in.position.xy - in.center;
    if (in.arc.w > 7.5) {
        return in.fill * halo_coverage(p, in.extent, in.radius, in.sigma);
    }
    if (in.arc.w > 6.5) {
        return rim_color(p, in.extent, in.radius, in.arc, in.border_color, in.fill);
    }
    if (in.arc.w > 5.5) {
        return in.fill * clamp(0.5 + rounded_box(p, in.extent, in.radius), 0.0, 1.0);
    }
    if (in.arc.w > 4.5) {
        return in.fill * clear_coverage(p, in.arc.z);
    }
    if (in.arc.w > 3.5) {
        return in.fill * magnifier_coverage(p, in.arc.z);
    }
    if (in.arc.w > 2.5) {
        return in.fill * chevrons_coverage(p, in.arc.z);
    }
    if (in.arc.w > 1.5) {
        return in.fill * check_coverage(p, in.extent, in.arc.z);
    }
    if (in.arc.w > 0.0) {
        return in.fill * arc_coverage(p, min(in.extent.x, in.extent.y), in.arc);
    }
    float distance = rounded_box(p, in.extent, in.radius);
    if (in.sigma >= 0.0) {
        float cover = in.sigma > 0.0
            ? 0.5 - 0.5 * erf_approximation(distance / (in.sigma * M_SQRT2_F))
            : clamp(0.5 - distance, 0.0, 1.0);
        return in.fill * cover;
    }
    float outer = clamp(0.5 - distance, 0.0, 1.0);
    float inner = outer;
    if (in.border > 0.0) {
        float2 extent = in.extent - in.border;
        inner = 0.0;
        if (extent.x > 0.0 && extent.y > 0.0) {
            float within = rounded_box(p, extent, max(in.radius - in.border, 0.0));
            inner = min(clamp(0.5 - within, 0.0, 1.0), outer);
        }
    }
    float ring = outer - inner;
    return in.border_color * ring + in.fill * (outer - in.border_color.a * ring);
}

// A shape's fill that takes the place of what is under it, by the part of
// each pixel that its outline covers, rather than going over it: its color
// and that part, which the blend takes of the second source, so that what
// is under it stays at its edges by the part that it leaves.
struct Knockout {
    float4 color [[color(0), index(0)]];
    float4 cover [[color(0), index(1)]];
};

fragment Knockout shape_knockout_fragment(ShapeFragment in [[stage_in]]) {
    float2 p = in.position.xy - in.center;
    float distance = rounded_box(p, in.extent, in.radius);
    // The rectangle's corners, outside its outline, or its inside.
    float cover = clamp(0.5 + (in.arc.w > 5.5 ? distance : -distance), 0.0, 1.0);
    Knockout out;
    out.color = in.fill * cover;
    out.cover = float4(cover);
    return out;
}

// A picture that fills a rectangle, in pixels, of a texture of its own,
// sampled of its mipmaps as it shrinks, its colors premultiplied as the
// frame's.
struct Picture {
    float2 position;
    float2 size;
    // How much of it shows, from 0 to 1.
    float opacity;
    float unused;
};

struct PictureFragment {
    float4 position [[position]];
    float opacity [[flat]];
    // Where in the picture, from 0 to 1.
    float2 at;
};

vertex PictureFragment picture_vertex(uint vertex_id [[vertex_id]],
                                      constant Picture &picture [[buffer(0)]],
                                      constant Viewport &viewport [[buffer(1)]]) {
    float2 at = corner(vertex_id);
    PictureFragment out;
    out.position = clip_space(picture.position + at * picture.size, viewport);
    out.at = at;
    out.opacity = picture.opacity;
    return out;
}

fragment float4 picture_fragment(PictureFragment in [[stage_in]],
                                 texture2d<float> picture [[texture(0)]]) {
    constexpr sampler smooth(filter::linear, mip_filter::linear, address::clamp_to_edge);
    return picture.sample(smooth, in.at) * in.opacity;
}

// A wallpaper: the part of a picture's copies, side by side, that a
// rectangle shows, in pixels.
struct Wallpaper {
    float2 position;
    float2 size;
    // Where a copy goes.
    float2 copy_position;
    float2 copy_size;
    float opacity;
    // 1 for copies side by side, 0 for one.
    float repeats;
};

struct WallpaperFragment {
    float4 position [[position]];
    float opacity [[flat]];
    float repeats [[flat]];
    // Where in the copy, from 0 to 1, and past it in the ones beside.
    float2 at;
};

vertex WallpaperFragment wallpaper_vertex(uint vertex_id [[vertex_id]],
                                          constant Wallpaper &wallpaper [[buffer(0)]],
                                          constant Viewport &viewport [[buffer(1)]]) {
    float2 place = wallpaper.position + corner(vertex_id) * wallpaper.size;
    WallpaperFragment out;
    out.position = clip_space(place, viewport);
    out.at = (place - wallpaper.copy_position) / wallpaper.copy_size;
    out.opacity = wallpaper.opacity;
    out.repeats = wallpaper.repeats;
    return out;
}

fragment float4 wallpaper_fragment(WallpaperFragment in [[stage_in]],
                                   texture2d<float> picture [[texture(0)]]) {
    constexpr sampler one(filter::linear, mip_filter::linear, address::clamp_to_edge);
    constexpr sampler many(filter::linear, mip_filter::linear, address::repeat);
    float4 color = in.repeats > 0 ? picture.sample(many, in.at) : picture.sample(one, in.at);
    return color * in.opacity;
}
