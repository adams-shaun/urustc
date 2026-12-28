// These functions call nothing. A register that the caller expects unchanged
// costs a save and a restore in each call of them.
typedef unsigned long word;

// Eight values and their address: more than there are registers that a function
// may change, but only if two of those are kept for the code generator itself.
// Nothing here needs them for that.
extern "C" __attribute__((noinline)) word mixed(word *p)
{
  word a = p[0];
  word b = p[1];
  word c = p[2];
  word d = p[3];
  word e = p[4];
  word f = p[5];
  word g = p[6];
  word h = p[7];
  a += b;
  b ^= c;
  c -= d;
  d += e;
  e ^= f;
  f -= g;
  g += h;
  h ^= a;
  a ^= b;
  b -= c;
  c += d;
  d ^= e;
  e -= f;
  f += g;
  g ^= h;
  h -= a;
  p[0] = a;
  p[1] = b;
  p[2] = c;
  p[3] = d;
  p[4] = e;
  p[5] = f;
  p[6] = g;
  p[7] = h;
  return a;
}

// The constant does not fit into the instruction and needs a register of its own.
extern "C" __attribute__((noinline)) word with_constant(word *p)
{
  word a = p[0];
  word b = p[1];
  word c = p[2];
  word d = p[3];
  word e = p[4];
  word f = p[5];
  word g = p[6];
  word h = p[7];
  a += b;
  b ^= c;
  c -= d;
  d += e;
  e ^= f;
  f -= g;
  g += h;
  h ^= a;
  a ^= b;
  b -= c;
  c += d;
  d ^= e;
  e -= f;
  f += g;
  g ^= h;
  h -= a;
  a ^= 0x123456789abcdef0UL;
  p[0] = a;
  p[1] = b;
  p[2] = c;
  p[3] = d;
  p[4] = e;
  p[5] = f;
  p[6] = g;
  p[7] = h;
  return a;
}

// More values than registers.
extern "C" __attribute__((noinline)) word crowded(word *p)
{
  word a = p[0];
  word b = p[1];
  word c = p[2];
  word d = p[3];
  word e = p[4];
  word f = p[5];
  word g = p[6];
  word h = p[7];
  word i = p[8];
  word j = p[9];
  word k = p[10];
  a += b;
  b ^= c;
  c -= d;
  d += e;
  e ^= f;
  f -= g;
  g += h;
  h ^= i;
  i -= j;
  j += k;
  k ^= a;
  a ^= b;
  b -= c;
  c += d;
  d ^= e;
  e -= f;
  f += g;
  g ^= h;
  h -= i;
  i += j;
  j ^= k;
  k -= a;
  p[0] = a;
  p[1] = b;
  p[2] = c;
  p[3] = d;
  p[4] = e;
  p[5] = f;
  p[6] = g;
  p[7] = h;
  p[8] = i;
  p[9] = j;
  p[10] = k;
  return a;
}

// The caller keeps values in registers across the calls.
extern "C" __attribute__((noinline)) word rounds(word *p, word n)
{
  word h = 7;
  word last = 1;
  for (word i = 0; i < n; ++i) {
    h = h * 31 + mixed(p);
    h = h * 31 + with_constant(p) + last;
    last = crowded(p) + i;
    h = h * 31 + last;
  }
  return h;
}

int main()
{
  word data[11];
  for (word i = 0; i < 11; ++i)
    data[i] = i * 1234567;
  return rounds(data, 5) == 9114118945923807645UL ? 0 : 1;
}
