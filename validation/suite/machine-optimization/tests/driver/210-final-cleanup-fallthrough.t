// Normal returns and exceptional exits share a destructor. The last
// cleanup must resume the exception after both destructors have run.
int trace;
struct Guard {
  int digit;
  ~Guard() { trace = 10 * trace + digit; }
};

__attribute__((noinline)) void work(int n) {
  if (n) throw n;
}

__attribute__((noinline)) int nested(int n) {
  Guard outer{1};
  if (n < 0) return -1;
  Guard inner{2};
  work(n);
  return 7;
}

int main() {
  if (nested(-1) != -1 || trace != 1) return 1;
  trace = 0;
  if (nested(0) != 7 || trace != 21) return 2;
  trace = 0;
  try {
    nested(5);
    return 3;
  } catch (int n) {
    return n != 5 || trace != 21;
  }
}
