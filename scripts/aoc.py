#!/usr/bin/env python3
"""Advent of Code 2026 helper, driven by the justfile."""

import html
import os
import re
import subprocess
import sys
import urllib.error
import urllib.parse
import urllib.request
from html.parser import HTMLParser
from pathlib import Path

YEAR = 2026
ROOT = Path(__file__).resolve().parent.parent
HOST = "https://adventofcode.com"
BASE = f"{HOST}/{YEAR}"
ART_START, ART_END = "<!-- aoc-art:start -->", "<!-- aoc-art:end -->"


def die(msg):
    sys.exit(f"error: {msg}")


# ---------------------------------------------------------------- http

def http(url, data=None):
    session = os.environ.get("AOC_SESSION", "").strip()
    if not session:
        die("AOC_SESSION is not set (copy .env.example to .env)")
    req = urllib.request.Request(
        url,
        data=urllib.parse.urlencode(data).encode() if data else None,
        headers={
            "Cookie": f"session={session}",
            "User-Agent": os.environ.get("AOC_USER_AGENT") or "aoc26-justfile",
        },
    )
    try:
        with urllib.request.urlopen(req, timeout=30) as r:
            return r.read().decode("utf-8")
    except urllib.error.HTTPError as e:
        hint = " (not unlocked yet?)" if e.code == 404 else ""
        die(f"HTTP {e.code} for {url}{hint}")
    except urllib.error.URLError as e:
        die(f"request to {url} failed: {e.reason}")


# ---------------------------------------------------------------- html -> markdown

class Md(HTMLParser):
    def __init__(self):
        super().__init__(convert_charrefs=True)
        self.out = []
        self.stack = []  # (tag, start index in out, extra)
        self.pre = 0
        self.code = 0
        self.skip = 0

    def last(self):
        for s in reversed(self.out):
            if s:
                return s[-1]
        return "\n"

    def block(self, n=2):
        text = "".join(self.out)
        have = len(text) - len(text.rstrip("\n"))
        if text:
            self.out.append("\n" * max(0, n - have))

    def handle_starttag(self, tag, attrs):
        a = dict(attrs)
        if tag in ("script", "style", "form"):
            self.skip += 1
        if self.skip:
            return
        if tag in ("h1", "h2", "h3"):
            self.block()
            self.out.append("#" * int(tag[1]) + " ")
        elif tag == "p":
            self.block()
        elif tag in ("ul", "ol"):
            self.block()
        elif tag == "li":
            self.block(1)
            self.out.append("- ")
        elif tag == "br":
            self.out.append("\n")
        elif tag == "pre":
            self.block()
            self.out.append("```text\n")
            self.pre += 1
        elif tag == "code" and not self.pre:
            self.stack.append((tag, len(self.out), None))
            self.code += 1
        elif tag == "em" and not (self.pre or self.code):
            self.stack.append((tag, len(self.out), None))
        elif tag == "a":
            self.stack.append((tag, len(self.out), a.get("href", "")))

    def handle_endtag(self, tag):
        if tag in ("script", "style", "form"):
            self.skip = max(0, self.skip - 1)
            return
        if self.skip:
            return
        if tag in ("h1", "h2", "h3", "p", "ul", "ol"):
            self.block()
        elif tag == "pre":
            if self.last() != "\n":
                self.out.append("\n")
            self.out.append("```\n\n")
            self.pre -= 1
        elif tag in ("code", "em", "a"):
            if tag == "code" and self.pre:
                return
            for i in range(len(self.stack) - 1, -1, -1):
                if self.stack[i][0] == tag:
                    _, idx, extra = self.stack.pop(i)
                    break
            else:
                return
            if tag == "code":
                self.code -= 1
            seg = "".join(self.out[idx:])
            del self.out[idx:]
            core = seg.strip()
            if not core:
                self.out.append(seg)
                return
            lead, trail = seg[: len(seg) - len(seg.lstrip())], seg[len(seg.rstrip()):]
            if tag == "code":
                wrapped = f"`{core}`"
            elif tag == "em":
                wrapped = f"**{core}**"
            else:
                href = urllib.parse.urljoin(f"{BASE}/", extra) if extra else ""
                wrapped = f"[{core}]({href})" if href else core
            self.out.append(lead + wrapped + trail)

    def handle_data(self, data):
        if self.skip:
            return
        if self.pre or self.code:
            self.out.append(data)
            return
        data = re.sub(r"\s+", " ", data)
        if self.last() == "\n":
            data = data.lstrip()
        data = re.sub(r"([\\*_`<])", r"\\\1", data)
        self.out.append(data)

    def text(self):
        s = "".join(self.out)
        s = "\n".join(l.rstrip() if "```" not in l else l for l in s.split("\n"))
        return re.sub(r"\n{3,}", "\n\n", s).strip() + "\n"


def to_markdown(fragment):
    p = Md()
    p.feed(fragment)
    p.close()
    return p.text()


def puzzle_markdown(page):
    parts = re.findall(
        r"<article\b.*?</article>|<p>Your puzzle answer was.*?</p>", page, re.S
    )
    if not parts:
        die("no puzzle text found on the page (bad session cookie?)")
    md = to_markdown("\n".join(parts))
    return re.sub(r"^## ", "# ", md, count=1)


# ---------------------------------------------------------------- calendar art

class Cal(HTMLParser):
    """Renders the calendar <pre> the way the site displays it: no animated
    train sprites or scripts, and a star only where the day's CSS class shows it."""

    def __init__(self):
        super().__init__(convert_charrefs=True)
        self.out = []
        self.train = 0  # div nesting depth inside <div id="train">
        self.script = 0
        self.day = ()  # css classes of the enclosing day <a>
        self.spans = []  # per open <span>: star kind it carries, or None

    def handle_starttag(self, tag, attrs):
        cls = (dict(attrs).get("class") or "").split()
        if tag == "div":
            if self.train or dict(attrs).get("id") == "train":
                self.train += 1
        elif tag == "script":
            self.script += 1
        elif tag == "a":
            self.day = tuple(cls)
        elif tag == "span":
            kind = next((k for k in ("verycomplete", "complete") if f"calendar-mark-{k}" in cls), None)
            self.spans.append(kind)

    def handle_endtag(self, tag):
        if tag == "div" and self.train:
            self.train -= 1
        elif tag == "script":
            self.script = max(0, self.script - 1)
        elif tag == "a":
            self.day = ()
        elif tag == "span" and self.spans:
            self.spans.pop()

    def handle_data(self, data):
        if self.train or self.script:
            return
        kind = next((k for k in reversed(self.spans) if k), None)
        if kind:
            shown = {
                "complete": "calendar-complete" in self.day or "calendar-verycomplete" in self.day,
                "verycomplete": "calendar-verycomplete" in self.day,
            }[kind]
            data = data if shown else " " * len(data)
        self.out.append(data)


def calendar_art(page):
    m = re.search(r'<pre class="calendar[^"]*">(.*?)</pre>', page, re.S)
    if not m:
        die("calendar not found on the main page")
    cal = Cal()
    cal.feed(m.group(1))
    cal.close()
    return "\n".join(l.rstrip() for l in "".join(cal.out).rstrip().split("\n"))


def update_root_readme():
    art = calendar_art(http(BASE))
    path = ROOT / "README.md"
    text = path.read_text()
    if ART_START not in text or ART_END not in text:
        die(f"{ART_START} / {ART_END} markers missing from README.md")
    head, rest = text.split(ART_START, 1)
    tail = rest.split(ART_END, 1)[1]
    path.write_text(f"{head}{ART_START}\n```text\n{art}\n```\n{ART_END}{tail}")
    print("root README calendar updated")


# ---------------------------------------------------------------- days

def parse_day(s):
    try:
        d = int(s)
    except ValueError:
        die(f"bad day: {s!r}")
    if not 1 <= d <= 25:
        die("day must be 1..25")
    return d


def crate(d):
    return f"day{d:02d}"


def crate_dir(d):
    p = ROOT / crate(d)
    if not p.is_dir():
        die(f"{crate(d)} does not exist; run `just init {d}`")
    return p


CARGO_TOML = """[package]
name = "{name}"
version = "0.1.0"
edition.workspace = true
publish.workspace = true
"""

MAIN_RS = """use std::{{env, fs, path::Path}};

fn part1(input: &str) -> String {{
    let _ = input;
    todo!("day {day} part 1")
}}

fn part2(input: &str) -> String {{
    let _ = input;
    todo!("day {day} part 2")
}}

/// `cargo run -p {name} -- 1|2` prints only that part's answer;
/// without arguments both parts are printed.
fn main() {{
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("input.txt");
    let input = fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("cannot read {{}}: {{e}} (run `just input {day}`)", path.display()));
    match env::args().nth(1).as_deref() {{
        Some("1") => println!("{{}}", part1(&input)),
        Some("2") => println!("{{}}", part2(&input)),
        _ => {{
            println!("part 1: {{}}", part1(&input));
            println!("part 2: {{}}", part2(&input));
        }}
    }}
}}

#[cfg(test)]
mod tests {{
    use super::*;

    const EXAMPLE: &str = "";

    #[test]
    #[ignore = "fill in the example and expected answer"]
    fn example_part1() {{
        assert_eq!(part1(EXAMPLE), "");
    }}

    #[test]
    #[ignore = "fill in the example and expected answer"]
    fn example_part2() {{
        assert_eq!(part2(EXAMPLE), "");
    }}
}}
"""


def fetch_input(d):
    (crate_dir(d) / "input.txt").write_text(http(f"{BASE}/day/{d}/input"))
    print(f"{crate(d)}/input.txt written")


def fetch_readme(d):
    (crate_dir(d) / "README.md").write_text(puzzle_markdown(http(f"{BASE}/day/{d}")))
    print(f"{crate(d)}/README.md written")


def cmd_init(d):
    p = ROOT / crate(d)
    if p.exists():
        die(f"{crate(d)} already exists")
    (p / "src").mkdir(parents=True)
    (p / "Cargo.toml").write_text(CARGO_TOML.format(name=crate(d)))
    (p / "src" / "main.rs").write_text(MAIN_RS.format(day=d, name=crate(d)))
    print(f"created {crate(d)}")
    for fn in (fetch_readme, fetch_input):
        try:
            fn(d)
        except SystemExit as e:
            print(f"warning: {e} -- retry with `just {fn.__name__.split('_')[1]} {d}`")


def run_day(d, part):
    crate_dir(d)
    cmd = ["cargo", "run", "-q", "--release", "-p", crate(d)]
    return subprocess.run(cmd + ([part] if part else []), cwd=ROOT, capture_output=bool(part))


def cmd_submit(d, part, answer):
    if part not in ("1", "2"):
        die("part must be 1 or 2")
    if not answer:
        r = run_day(d, part)
        if r.returncode:
            sys.stderr.write(r.stderr.decode())
            die(f"{crate(d)} failed")
        answer = r.stdout.decode().strip()
    if not answer:
        die("empty answer")
    print(f"submitting day {d} part {part}: {answer}")
    page = http(f"{BASE}/day/{d}/answer", {"level": part, "answer": answer})
    m = re.search(r"<article>(.*?)</article>", page, re.S)
    msg = to_markdown(m.group(1)).strip() if m else "(unrecognised response)"
    print(msg)
    if "That's the right answer" in msg:
        fetch_readme(d)
        update_root_readme()
    else:
        sys.exit(1)


def main():
    a = sys.argv[1:]
    if not a:
        die("usage: aoc.py init|input|readme|run|test|submit|art ...")
    cmd, args = a[0], a[1:]
    if cmd == "art":
        update_root_readme()
        return
    if not args:
        die(f"{cmd}: day required")
    d = parse_day(args[0])
    if cmd == "init":
        cmd_init(d)
    elif cmd == "input":
        fetch_input(d)
    elif cmd == "readme":
        fetch_readme(d)
    elif cmd == "run":
        sys.exit(run_day(d, args[1] if len(args) > 1 else "").returncode)
    elif cmd == "test":
        crate_dir(d)
        sys.exit(subprocess.run(["cargo", "test", "-p", crate(d)], cwd=ROOT).returncode)
    elif cmd == "submit":
        if len(args) < 2:
            die("usage: submit DAY PART [ANSWER]")
        cmd_submit(d, args[1], args[2] if len(args) > 2 else "")
    else:
        die(f"unknown command {cmd}")


if __name__ == "__main__":
    main()
