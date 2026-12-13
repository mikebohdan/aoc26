set dotenv-load := true

aoc := "python3 scripts/aoc.py"

# list recipes
default:
    @just --list

# create crate dayNN and fetch its input and puzzle text
init day:
    {{aoc}} init {{day}}

# (re)download the puzzle input
input day:
    {{aoc}} input {{day}}

# (re)download the puzzle text into dayNN/puzzle.md (gitignored)
puzzle day:
    {{aoc}} puzzle {{day}}

# run a day (release); optional part: `just run 1 2`
run day *part:
    {{aoc}} run {{day}} {{part}}

# run a day's tests
test day:
    {{aoc}} test {{day}}

# submit a part's answer (computed by the crate unless given); on success refreshes puzzle.md and calendar.md
submit day part answer="":
    {{aoc}} submit {{day}} {{part}} {{answer}}

# download your calendar ASCII art into calendar.md (gitignored)
art:
    {{aoc}} art
