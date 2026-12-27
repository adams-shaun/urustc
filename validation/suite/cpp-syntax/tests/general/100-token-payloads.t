// Reuse the token storage across literals, keywords and punctuation.
template<class T> struct Box {};
Box<Box<int>> nested;
const char *word = "one" "two";
double scale = 0.5;
int shift(int n) { return (n >> 1) + (word[0] == 'o'); }
unsigned long long operator ""_tag(unsigned long long);
auto mark = 12_tag;
