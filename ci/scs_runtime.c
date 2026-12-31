/*
 * AX-098 ShadowCallStack runtime for the CI harness (AArch64 Linux).
 *
 * Clang's -fsanitize=shadow-call-stack instruments every function carrying the
 * `shadowcallstack` attribute to save/restore x30 through x18, but compiler-rt ships no
 * runtime for it and Linux AArch64 does not reserve x18. ci/sanitizers.py compiles this file
 * WITHOUT -fsanitize=shadow-call-stack (with -ffixed-x18 so the compiler leaves x18 alone) and
 * links it with -Wl,--wrap=main:
 *
 *   __wrap_main initializes x18 to the top of a static shadow stack, then calls the real
 *   (instrumented) Archx main. Every other external call the Archx object makes is routed
 *   through generated `__wrap_<symbol>` stubs that preserve x18 and x30 across the real libc
 *   call, so glibc may freely clobber x18 without corrupting the shadow stack pointer.
 *
 * The Archx corpus is single-threaded; a multi-threaded embedding would need this shadow stack
 * allocation per thread (and a runtime hook on thread creation).
 */
#include <stdint.h>

#define ARCHX_SCS_STACK_SIZE (1u << 20)

static unsigned char archx_scs_stack[ARCHX_SCS_STACK_SIZE] __attribute__((aligned(16)));

extern int __real_main(int argc, char **argv);

int __wrap_main(int argc, char **argv, char **envp) {
    (void)envp;
    uintptr_t base = (uintptr_t)archx_scs_stack;
    /* The instrumented prologue is `str x30, [x18], #8`: x18 grows upward from the base. */
    __asm__ volatile("mov x18, %0" : : "r"(base) : "x18");
    return __real_main(argc, argv);
}
