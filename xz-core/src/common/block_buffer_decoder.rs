use crate::types::*;
use core::mem::MaybeUninit;
use core::ptr::NonNull;
/// `in_pos` and `out_pos` advance past what was decoded on success and stay
/// where they were otherwise.
///
/// # Safety
/// `block.filters` must be NULL or a chain that `LZMA_VLI_UNKNOWN` ends.
pub unsafe fn lzma_block_buffer_decode(
    block: &mut lzma_block,
    allocator: *const lzma_allocator,
    input: &[u8],
    in_pos: &mut size_t,
    out: &mut [MaybeUninit<u8>],
    out_pos: &mut size_t,
) -> lzma_ret {
    if *in_pos > input.len() || *out_pos > out.len() {
        return LZMA_PROG_ERROR;
    }
    let mut block_decoder: lzma_next_coder = LZMA_NEXT_CODER_INIT;
    let mut ret: lzma_ret = lzma_block_decoder_init(
        ::core::ptr::addr_of_mut!(block_decoder),
        allocator,
        NonNull::from(&mut *block),
    );
    if ret == LZMA_OK {
        let in_start: size_t = *in_pos;
        let out_start: size_t = *out_pos;
        ret = block_decoder.code(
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
                if *in_pos == input.len() {
                    ret = LZMA_DATA_ERROR;
                } else {
                    ret = LZMA_BUF_ERROR;
                }
            }
            *in_pos = in_start;
            *out_pos = out_start;
        }
    }
    lzma_next_end(::core::ptr::addr_of_mut!(block_decoder), allocator);
    ret
}
