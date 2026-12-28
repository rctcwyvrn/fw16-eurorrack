#!/usr/bin/env bash
# Installs the Daisy bootloader, once for each board.
#
# First put the Daisy into its built-in installer: hold BOOT, press and release RESET, release BOOT.
set -euo pipefail
log=$(mktemp)
trap 'rm -f "$log"' EXIT
# "leave" starts it. dfu-util then reports an error, because the Daisy is gone.
dfu-util -d ,0483:df11 -a 0 -s 0x08000000:leave -D "$DAISY_BOOTLOADER" | tee "$log" ||
  grep -q "File downloaded successfully" "$log"
