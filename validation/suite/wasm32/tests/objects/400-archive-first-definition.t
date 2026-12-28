// Both archive members define the same long name. Only the first should
// be pulled in, and its two similarly named symbols must stay distinct.
extern "C" int library_configuration_for_selected_platform();
extern "C" int observe() {
    return library_configuration_for_selected_platform();
}
