#[cfg(target_arch = "x86_64")]
const WORD_COUNT: usize = 3;
#[cfg(not(target_arch = "x86_64"))]
const WORD_COUNT: usize = 0;

// Stack space to pass as the last argument on calls to Ein functions.
//
// On x86-64, Ein functions may overwrite the word above their return addresses
// on tail calls even with no argument on machine stacks. The C calling
// convention does not reserve the word. In its 64-bit System V variant, three
// words are always passed on machine stacks. The space is empty on the other
// platforms.
#[repr(C)]
#[derive(Default)]
pub struct ArgumentArea([usize; WORD_COUNT]);
