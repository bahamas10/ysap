Shoutouts Scripts
==================

Requires a youtube and patreon CSV.

``` bash
make
./patreon-shoutouts member-shoutouts/patreon.csv member-shoutouts/youtube.csv

# optional delay in microseconds
./patreon-shoutouts member-shoutouts/patreon.csv member-shoutouts/youtube.csv 16000
```

Print the credits once

``` bash
cd member-shoutouts
cargo run -q -- --patreon patreon.csv --youtube youtube.csv
```
