set dotenv-load


download DAY:
    #!/bin/bash
    padded_day=$(printf "%02d" {{DAY}})
    mkdir -p year-$YEAR/day-$padded_day
    wget --header "Cookie: $COOKIE" https://adventofcode.com/$YEAR/day/{{DAY}}/input -O year-$YEAR/day-$padded_day/input1.txt
