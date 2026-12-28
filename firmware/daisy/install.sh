#!/usr/bin/env bash
# Installs a program on a Daisy that is connected over USB. `cargo run` calls it.
#
# If our program already runs, it restarts into the installer by itself. Otherwise use the buttons.
# With the Daisy bootloader: press RESET, and then BOOT while the light pulses, so that it waits.
# Without it (--features alone): hold BOOT, press and release RESET, release BOOT.
set -euo pipefail
program=$1
rust-objcopy -O binary "$program" "$program.bin"

# where the program starts tells how it was built
start=$(rust-size -A --radix=16 "$program" | awk '$1 == ".vector_table" { print $3 }')
case $start in
  0x24000000) address=0x90040000 ;; # the bootloader copies it from there
  0x8000000) address=0x08000000 ;;
  *) echo "the program starts at $start, which is wrong" >&2; exit 1 ;;
esac
echo "$(stat -c %s "$program.bin") bytes for $address"

# from the main folder, because this one builds for the Daisy
(cd ../.. && cargo run --quiet --package rack-send -- --install) ||
  echo "Now use the buttons on the Daisy (see README.md). Waiting for its installer..." >&2

# "leave" starts the new program. dfu-util then reports an error, because the Daisy is gone.
dfu-util --wait -d ,0483:df11 -a 0 -s "$address:leave" -D "$program.bin" | tee "$program.log" ||
  grep -q "File downloaded successfully" "$program.log"
