use crate::types::*;
use core::mem::MaybeUninit;
/// `in_pos` and `out_pos` advance past what was decoded on success and stay
/// where they were otherwise.
///
/// # Safety
/// Every `options` in `filters` must be NULL or the options struct its `id`
/// names.
pub unsafe fn lzma_raw_buffer_decode(
    filters: &[lzma_filter],
    allocator: *const lzma_allocator,
    input: &[u8],
    in_pos: &mut size_t,
    out: &mut [MaybeUninit<u8>],
    out_pos: &mut size_t,
) -> lzma_ret {
    if *in_pos > input.len() || *out_pos > out.len() {
        return LZMA_PROG_ERROR;
    }
    let mut next: lzma_next_coder = LZMA_NEXT_CODER_INIT;
    let ret: lzma_ret = lzma_raw_decoder_init(::core::ptr::addr_of_mut!(next), allocator, filters);
    if ret != LZMA_OK {
        return ret;
    }
    let in_start: size_t = *in_pos;
    let out_start: size_t = *out_pos;
    let mut ret: lzma_ret = next.code(
        allocator,
        input.as_ptr(),
        in_pos,
        input.len(),
        out.as_mut_ptr().cast(),
        out_pos,
        out.len(),
        LZMA_FINISH,
    );
    if ret == LZMA_STREAM_END {
        ret = LZMA_OK;
    } else {
        if ret == LZMA_OK {
            if *in_pos != input.len() {
                ret = LZMA_BUF_ERROR;
            } else if *out_pos != out.len() {
                ret = LZMA_DATA_ERROR;
            } else {
                let mut tmp: [u8; 1] = [0; 1];
                let mut tmp_pos: size_t = 0;
                next.code(
                    allocator,
                    input.as_ptr(),
                    in_pos,
                    input.len(),
                    ::core::ptr::addr_of_mut!(tmp) as *mut u8,
                    ::core::ptr::addr_of_mut!(tmp_pos),
                    1,
                    LZMA_FINISH,
                );
                if tmp_pos == 1 {
                    ret = LZMA_BUF_ERROR;
                } else {
                    ret = LZMA_DATA_ERROR;
                }
            }
        }
        *in_pos = in_start;
        *out_pos = out_start;
    }
    lzma_next_end(::core::ptr::addr_of_mut!(next), allocator);
    ret
}
