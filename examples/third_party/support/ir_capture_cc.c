/*
 * ir_capture_cc.c - transparent compiler wrapper for the third-party test harness.
 *
 * Archx invokes $ARCHX_CC with a temporary .ll file for every module in a build. This wrapper
 * copies each such .ll into $ARCHX_IR_CAPTURE_DIR before forwarding the original argv to
 * $ARCHX_REAL_CC, so the harness can recompile the captured whole-program IR with sanitizer or
 * leak-check flags without changing the compiler. Not part of Archx itself.
 */
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#ifdef _WIN32
#include <process.h>
#else
#include <unistd.h>
#endif

static int ends_with_ll(const char *s) {
    size_t n = strlen(s);
    return n >= 3 && s[n - 3] == '.' && (s[n - 2] == 'l' || s[n - 2] == 'L') &&
           (s[n - 1] == 'l' || s[n - 1] == 'L');
}

static const char *base_name(const char *path) {
    const char *slash = strrchr(path, '/');
    const char *bslash = strrchr(path, '\\');
    const char *best = path;
    if (slash && slash + 1 > best) best = slash + 1;
    if (bslash && bslash + 1 > best) best = bslash + 1;
    return best;
}

static void copy_file(const char *src, const char *dst) {
    FILE *in = fopen(src, "rb");
    if (!in) return;
    FILE *out = fopen(dst, "wb");
    if (!out) {
        fclose(in);
        return;
    }
    char buf[65536];
    size_t got;
    while ((got = fread(buf, 1, sizeof buf, in)) > 0) {
        fwrite(buf, 1, got, out);
    }
    fclose(out);
    fclose(in);
}

int main(int argc, char **argv) {
    const char *real = getenv("ARCHX_REAL_CC");
    if (!real || !*real) {
        fprintf(stderr, "ir_capture_cc: ARCHX_REAL_CC is not set\n");
        return 127;
    }
    const char *dir = getenv("ARCHX_IR_CAPTURE_DIR");
    if (dir && *dir) {
        for (int i = 1; i < argc; i++) {
            if (ends_with_ll(argv[i])) {
                const char *base = base_name(argv[i]);
                char dst[4096];
                snprintf(dst, sizeof dst, "%s/%s", dir, base);
                copy_file(argv[i], dst);
            }
        }
    }
    char **args = (char **)malloc(sizeof(char *) * (size_t)(argc + 1));
    if (!args) return 1;
    args[0] = (char *)real;
    for (int i = 1; i < argc; i++) args[i] = argv[i];
    args[argc] = NULL;
#ifdef _WIN32
    intptr_t rc = _spawnv(_P_WAIT, real, (const char *const *)args);
    free(args);
    return rc < 0 ? 1 : (int)rc;
#else
    execv(real, args);
    perror("ir_capture_cc: execv");
    return 127;
#endif
}
