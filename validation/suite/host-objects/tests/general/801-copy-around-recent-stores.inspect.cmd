set -eu
# The reads of the source in function $1, as "offset width". `(%rsi)` stands
# in front of the comma in a read and behind it in a store.
reads() {
  objdump -d --no-show-raw-insn "__OBJ1__" | sed -n "/<$1>:/,/ret/p" |
    sed -nE 's/^.*[[:space:]](0x[0-9a-f]+)?\(%rsi\),%([a-z]+[0-9]*[a-z]?)$/0\1 \2/p' |
    sed -E 's/^00x/0x/; s/xmm[0-9]+$/16/; s/(r[0-9]+d|e[a-z]+)$/4/; s/r[0-9a-z]+$/8/' |
    while read -r at width; do echo "$((at)) $width"; done
}
echo fill_moves_are_few "$(reads fill | awk 'END { print (NR > 0 && NR <= 12) ? "yes" : "no" }')"
echo fill_reads_that_wait "$(reads fill | awk '$1 < 8 && $2 > 4' | grep -c . || true)"
echo patch_moves_are_few "$(reads patch | awk 'END { print (NR > 0 && NR <= 12) ? "yes" : "no" }')"
echo patch_reads_that_wait "$(reads patch | awk '$1 < 64 && $1 + $2 > 56 && $2 > 8' | grep -c . || true)"
