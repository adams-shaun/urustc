set -eu
calls() { readelf -Wr "$1" | awk -v type="$2" '$3 ~ type && $5 == "provided"' | grep -c . || true; }
echo through_got "$(calls "__OBJ1__" 'R_X86_64_GOTPCRELX')"
echo through_plt "$(calls "__OBJ1__" 'R_X86_64_(PLT32|PC32)')"
echo own_through_got "$(readelf -Wr "__OBJ1__" | grep GOTPCREL | grep -c own || true)"
