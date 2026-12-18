/* Minimal Cortex-M pre-RAM hook for UV-98 Plus Stage0.
 *
 * Called by cortex-m-rt Reset before .data/.bss initialization.
 * No Rust, stack, RAM, literal pool, peripheral access or subroutine calls.
 * PRIMASK is set and left set for the post-RAM entry point.
 */
.syntax unified
.thumb

.section .text.__pre_init, "ax", %progbits
.balign 2
.global __pre_init
.type __pre_init, %function
.thumb_func
__pre_init:
    cpsid i
    bx lr
.size __pre_init, . - __pre_init
