struct Cleanup {
	int& count;
	~Cleanup() { ++count; }
};

int raise(int value);

inline __attribute__((noinline)) int shared(int value, int& count)
{
	Cleanup cleanup{count};
	return raise(value) + 1;
}

int other(int value, int& count);

__attribute__((noinline)) int plain(int value) { return raise(value) * 2; }

__attribute__((noinline)) int nested(int value, int& count)
{
	Cleanup outer{count};
	Cleanup inner{count};
	return plain(value) + 3;
}

int main()
{
	int count = 0;
	int caught = 0;
	for (int value = 1; value <= 3; ++value) {
		try {
			if (value != 2)
				caught += shared(value, count);
			caught += nested(value, count);
			caught += other(value, count);
		} catch (int error) {
			caught += error;
		}
	}
	return count * 10 + caught;
}
