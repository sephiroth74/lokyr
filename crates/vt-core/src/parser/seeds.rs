//! Seeds for the parser's fuzz target, taken from the inputs of the tests:
//! the corpus and the prefixes of the reference tests, and the lines of
//! Markus Kuhn's UTF-8 stress test that are not plain ASCII.

use std::path::PathBuf;
use std::{env, fs};

use super::reference::{CORPUS, PREFIXES, PROBE};

const KUHN: &[u8] = include_bytes!("../../testdata/UTF-8-test.txt");

/// Inline images' sequences, iTerm2's of headers of PNG, GIF and JPEG, and
/// kitty's of chunks, compression, placements, those that the text shows,
/// queries and deletions, which arbitrary bytes would hardly make.
const IMAGES: [&[u8]; 8] = [
    b"\x1b]1337;File=inline=1;width=3;height=2:iVBORw0KGgoAAAANSUhEUgAAAAoAAAAKCAYAAAA=\x07",
    b"\x1b]1337;File=inline=1;doNotMoveCursor=1;preserveAspectRatio=0;width=50%;height=40px:R0lGODlhCgAKAA==\x1b\\",
    b"\x1b]1337;File=name=eA==;size=20;inline=1:/9j/4AAEAAD/wAARCAAKAAw=\x07",
    b"\x1b_Ga=T,f=100,i=1,m=1;iVBORw0KGgoAAAAN\x1b\\\x1b_Gm=0;SUhEUgAAAAoAAAAKCAYAAAA=\x1b\\",
    b"\x1b_Ga=t,f=24,s=4,v=4,o=z,I=7,q=1;eJzj4iINAAAuIAHh\x1b\\\x1b_Ga=p,I=7,c=3,r=2,C=1,z=-1,x=1,y=1,w=2,h=2\x1b\\",
    b"\x1b_Ga=T,f=32,s=1,v=1,i=1,p=1;AAAAAA==\x1b\\\x1b_Ga=T,f=32,s=1,v=1,i=2,p=1,P=1,Q=1,H=-1,V=2;AAAAAA==\x1b\\\x1b_Ga=p,i=1,P=2\x1b\\\x1b_Ga=d,d=i,i=1\x1b\\",
    b"\x1b_Ga=q,f=32,s=1,v=1,i=31;AAAAAA==\x1b\\\x1b_Ga=d,d=A\x1b\\\x1b_Ga=t,t=f,i=2;L3RtcC94\x1b\\",
    b"\x1b_Ga=T,U=1,f=32,s=1,v=1,i=42,p=1,c=2,r=2;AAAAAA==\x1b\\\x1b[38;5;42;58;5;1m\xf4\x8e\xbb\xae\xcc\x85\xcc\x85\xf4\x8e\xbb\xae\r\n\xf4\x8e\xbb\xae\xcc\x8d\xf4\x8e\xbb\xae\x1b_Ga=p,i=42,P=42,Q=1,H=1\x1b\\\x1b_Ga=q,i=1,e=T,U=1\x1b\\\x1b_Ga=d,d=r,x=1,y=50\x1b\\",
];

/// Sixel images: the outputs of two encoders that the decoder's tests
/// keep, and strings of the commands that they leave out (HLS colors,
/// aspect ratios, repeats and transparency), a register past the last and
/// a cut one.
const SIXELS: [&[u8]; 8] = [
    include_bytes!("../../testdata/sixel/quad-img2sixel.six"),
    include_bytes!("../../testdata/sixel/quad-chafa.six"),
    include_bytes!("../../testdata/sixel/stripes-img2sixel.six"),
    include_bytes!("../../testdata/sixel/stripes-chafa.six"),
    b"\x1bP0;1;0q\"2;1;4;3#1;1;120;50;100#2;1;240;25;0!4~$#2!2?!2N-#1!3@\x1b\\",
    b"\x1bPq\"30;20;2;2#1025;2;100;0;0#1~~$#0;3;1;2;3?-~\x1b\\",
    b"\x1b[?1070l\x1bPq#5;2;0;0;100\x1b\\\x1bPq#5!9999~\x1b\\\x1b[?1070h\x1b[?1070$p",
    b"\x1bP;2;q#3;2;50;50;50~~@@vv@@~~@@~~$#2??}}GG}}??}}??-\x18ok",
];

/// What a program says of drops: its ask, of types and a machine, in parts
/// too, its answers, its requests of a type, a file and a folder's entry,
/// a drop's end, a query and the ask's end; and of a drag of its own, its
/// offer, with data and pictures sent ahead, its start, its data in parts,
/// an error, another picture and its end.
const DROPS: [&[u8]; 5] = [
    b"\x1b]72;t=a:i=3;text/uri-list text/plain\x1b\\\x1b]72;t=a:x=1;2:abc\x1b\\\x1b]72;t=m:o=1;text/plain\x1b\\\x1b]72;t=A\x1b\\",
    b"\x1b]72;t=a:m=1;text/uri\x1b\\\x1b]72;m=0;-list\x1b\\\x1b]72;t=r:x=1\x1b\\\x1b]72;t=r:x=1:y=2\x1b\\\x1b]72;t=r:Y=2:x=1\x1b\\\x1b]72;t=r:Y=2\x1b\\\x1b]72;t=r:o=1\x1b\\",
    b"\x1b]72;t=q:i=7\x1b\\\x1b]72;t=a;*/*\x07\x1b]72;t=m:o=2\x07\x1b]72;t=o:x=1;\x1b\\\x1bc",
    b"\x1b]72;t=o:x=1:i=4;2:abc\x1b\\\x1b]72;t=o:o=3;text/uri-list text/plain\x1b\\\x1b]72;t=p:x=0:m=1;ZmlsZTov\x1b\\\x1b]72;m=1;Ly90bXAv\x1b\\\x1b]72;t=p:x=0:m=0;\x1b\\\x1b]72;t=p:x=-1:y=32:X=1:Y=1;/wAAgA==\x1b\\\x1b]72;t=p:x=-1:m=0;\x1b\\\x1b]72;t=P:x=-1\x1b\\",
    b"\x1b]72;t=e:y=1:m=1;aGVs\x1b\\\x1b]72;m=0;bG8=\x1b\\\x1b]72;t=e:y=1:m=0;\x1b\\\x1b]72;t=E:y=1;EIO:no\x1b\\\x1b]72;t=P:x=1\x1b\\\x1b]72;t=o:o=1;text/plain\x1b\\\x1b]72;t=p:x=-1:y=0:X=6:Y=4;YSBi\x1b\\\x1b]72;t=P:x=-1\x1b\\\x1b]72;t=E:y=-1\x1b\\\x1b]72;t=o:x=2\x1b\\",
];

/// Every seed.
fn seeds() -> Vec<Vec<u8>> {
    let corpus = CORPUS.iter().map(|input| input.to_vec());
    let prefixes = PREFIXES.iter().map(|&(prefix, _)| [prefix, PROBE].concat());
    let kuhn = KUHN
        .split(|&byte| byte == b'\n')
        .filter(|line| !line.is_ascii())
        .map(<[u8]>::to_vec);
    let images = IMAGES
        .iter()
        .chain(&SIXELS)
        .chain(&DROPS)
        .map(|input| input.to_vec());
    corpus.chain(prefixes).chain(kuhn).chain(images).collect()
}

#[test]
fn there_is_a_seed_for_every_input() {
    let seeds = seeds();
    assert!(seeds.len() > CORPUS.len() + PREFIXES.len());
    assert!(seeds.iter().all(|seed| !seed.is_empty()));
}

/// Writes the seeds, one per file, to the directory that the
/// `LOKYR_FUZZ_SEEDS` environment variable names.
#[test]
#[ignore = "it writes files, for `just fuzz`"]
fn export_fuzz_seeds() {
    let dir = PathBuf::from(
        env::var_os("LOKYR_FUZZ_SEEDS").expect("LOKYR_FUZZ_SEEDS names the seed directory"),
    );
    fs::create_dir_all(&dir).expect("the seed directory can be created");
    for (index, seed) in seeds().iter().enumerate() {
        fs::write(dir.join(format!("seed-{index:03}")), seed).expect("a seed can be written");
    }
}
