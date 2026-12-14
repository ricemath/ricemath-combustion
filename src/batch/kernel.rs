//! Lane kernels of the batch API. This kernel is scalar: each lane runs the scalar function.

/// The largest number of lanes that one kernel call handles.
pub(super) const MAX_LANES: usize = 64;

/// Runs `f` on each lane of one chunk (at most `MAX_LANES` lanes), in order.
pub(super) fn lanes<T: Copy, R>(input: &[T], out: &mut [R], f: impl Fn(T) -> R) {
    for (x, y) in input.iter().zip(out.iter_mut()) {
        *y = f(*x);
    }
}

/// The name of the kernel in use.
pub(super) const NAME: &str = "scalar";
