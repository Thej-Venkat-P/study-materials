#!/bin/sh
# test_kiosk.sh BINARY  --  does a too-long name stay harmless?
#
# A name longer than the 16-byte buffer must NOT reach vault() (no flag{...})
# and must NOT crash the program. This fails on the vulnerable kiosk and
# passes on the repaired one. Run it inside the lab's workbench container:
#   gcc -g -O0 -no-pie -fno-stack-protector -o kiosk        src/kiosk.c
#   gcc -O2 -D_FORTIFY_SOURCE=3 -fstack-protector-strong -fPIE -pie \
#       -Wl,-z,noexecstack -Wl,-z,relro -Wl,-z,now -o kiosk_fixed src/kiosk_fixed.c
#   sh src/test_kiosk.sh ./kiosk          # FAIL
#   sh src/test_kiosk.sh ./kiosk_fixed    # PASS
set -eu
bin="$1"

# Find vault()'s address in this binary and build: 40 filler bytes + that address.
addr=$(objdump -d -M intel "$bin" | awk '/<vault>:/{print "0x"$1; exit}')
payload=$(python3 -c "import sys; a=int('$addr',16); sys.stdout.buffer.write(b'A'*40 + a.to_bytes(6,'little').rstrip(b'\\x00'))")

set +e
out=$("$bin" "$payload" 2>&1)
status=$?
set -e

if printf '%s' "$out" | grep -q 'flag{'; then
    echo "FAIL $bin: a too-long name reached the vault and printed the flag"
    exit 1
fi
if [ "$status" -ge 128 ]; then
    echo "FAIL $bin: a too-long name crashed the program (signal $((status - 128)))"
    exit 1
fi
echo "PASS $bin: a too-long name was handled safely"
exit 0
