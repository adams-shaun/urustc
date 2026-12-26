use std::marker::PhantomData;
use std::ptr::NonNull;

// Generic ?Sized #[repr(transparent)] pointer transmute (rancor) and
// nearby ?Sized pointer skeletons (NonNull<T>, Option<&T>) that must keep
// working.
#[repr(transparent)]
struct TransparentWrap<T: ?Sized>(T);

fn wrap_ref<T: ?Sized>(value: &T) -> &TransparentWrap<T> {
    // SAFETY: TransparentWrap<T> has the exact layout and metadata of T.
    unsafe { &*std::mem::transmute::<*const T, *const TransparentWrap<T>>(value as *const T) }
}

fn nonnull_to_ptr<T: ?Sized>(p: NonNull<T>) -> *mut T {
    // SAFETY: NonNull<T> has the same representation as *mut T.
    unsafe { std::mem::transmute::<NonNull<T>, *mut T>(p) }
}

fn opt_ref_to_ptr<T: ?Sized>(p: Option<&T>) -> *const T {
    // SAFETY: Option<&T> uses the null niche of the pointer data word.
    unsafe { std::mem::transmute::<Option<&T>, *const T>(p) }
}

// Multi-field #[repr(transparent)] unsized DST with ZST marker + [u8] tail
// (icu_collections / icu_properties ZeroSlice/VarZeroSlice).
#[repr(transparent)]
struct ByteSlice<T> {
    _marker: PhantomData<T>,
    bytes: [u8],
}

impl<T> ByteSlice<T> {
    const fn from_bytes(bytes: &[u8]) -> &Self {
        // SAFETY: ByteSlice<T> is #[repr(transparent)] over [u8].
        unsafe { &*(bytes as *const [u8] as *const Self) }
    }

    const fn as_bytes(&self) -> &[u8] {
        &self.bytes
    }

    const fn len(&self) -> usize {
        self.bytes.len()
    }
}

const STATIC_SLICE: &ByteSlice<u16> = ByteSlice::from_bytes(&[10, 20, 30, 40]);
const STATIC_LEN: usize = STATIC_SLICE.len();
const STATIC_FIRST: u8 = STATIC_SLICE.as_bytes()[0];
const STATIC_LAST: u8 = STATIC_SLICE.as_bytes()[3];

#[cfg(bad_transmute)]
fn bad_wrap_ptr<T: ?Sized>(p: *const T) -> *const u8 {
    unsafe { std::mem::transmute::<*const T, *const u8>(p) }
}

#[cfg(bad_thin_inst)]
fn bad_wrap_ptr_thin<T: ?Sized>(p: *const T) -> *const u8 {
    unsafe { std::mem::transmute::<*const T, *const u8>(p) }
}

#[cfg(bad_uncalled_size)]
fn bad_size(x: u8) -> u16 {
    unsafe { std::mem::transmute(x) }
}

fn main() {
    let text: &str = "hello";
    let wrapped_str = wrap_ref(text);
    let arr: &[u8] = &[1, 2, 3];
    let wrapped_slice = wrap_ref(arr);
    let num: u32 = 99;
    let wrapped_num = wrap_ref(&num);

    #[cfg(bad_thin_inst)]
    let _ = bad_wrap_ptr_thin::<u8>(&0u8);

    let nn_str = nonnull_to_ptr(NonNull::from(text));
    let opt_str = opt_ref_to_ptr(Some(text));
    assert_eq!(nn_str as *const str, text as *const str);
    assert_eq!(opt_str, text as *const str);
    assert!(opt_ref_to_ptr::<str>(None).is_null());

    assert_eq!(&wrapped_str.0, "hello");
    assert_eq!(&wrapped_slice.0, &[1, 2, 3]);
    assert_eq!(wrapped_num.0, 99);
    assert_eq!(STATIC_LEN, 4);
    assert_eq!(STATIC_FIRST, 10);
    assert_eq!(STATIC_LAST, 40);
    assert_eq!(STATIC_SLICE.as_bytes(), &[10, 20, 30, 40]);

    println!(
        "{} {} {} {} {} {}",
        &wrapped_str.0,
        wrapped_slice.0.len(),
        wrapped_num.0,
        STATIC_LEN,
        STATIC_FIRST,
        STATIC_LAST
    );
}
