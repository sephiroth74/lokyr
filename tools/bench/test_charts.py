"""Tests of the charts' layout, which `just test-bench-tools` runs."""
import re
import unittest

import charts


class Layout(unittest.TestCase):
    def test_a_long_subtitle_wraps_within_the_chart_and_moves_its_content_down(self):
        short = "Less is better"
        long = ("The startup's gap to a minimal app, then to ttybench's floor app; a key to "
                "its echo, at 60 Hz; less is better, of every release since 1.1.0")
        self.assertEqual(charts.subtitle_lines(short), [short])
        lines = charts.subtitle_lines(long)
        self.assertEqual(len(lines), 2)
        self.assertEqual(" ".join(lines), long)
        for line in lines:
            self.assertLessEqual(charts.text_width(line, charts.SUBTITLE_SIZE), charts.WIDTH - 40)
        self.assertEqual(charts.top_of(long), charts.top_of(short) + charts.SUBTITLE_LINE)
        svg = "".join(charts.header("Starting", long, 300))
        self.assertEqual(len(re.findall(r'<text class="secondary" x="16"', svg)), 2)


if __name__ == "__main__":
    unittest.main()
