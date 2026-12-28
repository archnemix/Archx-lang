/*
 * windows_leakcheck.c - a portable Windows allocation tracker for Archx test programs.
 *
 * The local Windows zig-clang toolchain cannot link ASan/LSan runtimes and lld-link does not
 * implement GNU ld's --wrap. This shim replaces malloc/calloc/realloc/free at link time and
 * tracks live blocks in a flat table; an atexit destructor reports whether any block remained
 * allocated when the program exited cleanly and exits nonzero on a leak. It is the Windows
 * fallback for the ASan+LSan / leakcheck gates and is only used by the third-party test
 * harness, never by the compiler.
 */
#include <stddef.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <windows.h>

#define TRACK_MAX 400000

static void *g_ptr[TRACK_MAX];
static size_t g_size[TRACK_MAX];
static int g_live = 0;
static int g_ready = 0;
static CRITICAL_SECTION g_lock;
static int g_lock_ready = 0;

static void lock_table(void) {
    if (g_lock_ready) EnterCriticalSection(&g_lock);
}

static void unlock_table(void) {
    if (g_lock_ready) LeaveCriticalSection(&g_lock);
}

static void track(void *p, size_t size) {
    if (!p) return;
    lock_table();
    for (int i = 0; i < g_live; i++) {
        if (g_ptr[i] == p) {
            g_size[i] = size;
            unlock_table();
            return;
        }
    }
    if (g_live < TRACK_MAX) {
        g_ptr[g_live] = p;
        g_size[g_live] = size;
        g_live++;
    }
    unlock_table();
}

static size_t untrack(void *p) {
    size_t old_size = 0;
    if (!p) return 0;
    lock_table();
    for (int i = 0; i < g_live; i++) {
        if (g_ptr[i] == p) {
            old_size = g_size[i];
            g_ptr[i] = g_ptr[g_live - 1];
            g_size[i] = g_size[g_live - 1];
            g_live--;
            break;
        }
    }
    unlock_table();
    return old_size;
}

void *malloc(size_t size) {
    void *p = HeapAlloc(GetProcessHeap(), 0, size ? size : 1);
    if (g_ready) track(p, size);
    return p;
}

void *calloc(size_t nmemb, size_t size) {
    size_t total = nmemb * size;
    void *p = HeapAlloc(GetProcessHeap(), HEAP_ZERO_MEMORY, total ? total : 1);
    if (g_ready) track(p, total);
    return p;
}

void *realloc(void *old, size_t size) {
    if (!old) return malloc(size);
    if (size == 0) {
        free(old);
        return NULL;
    }
    size_t old_size = untrack(old);
    void *p = HeapAlloc(GetProcessHeap(), 0, size);
    if (!p) return NULL;
    size_t copy = old_size < size ? old_size : size;
    if (copy > 0) memcpy(p, old, copy);
    HeapFree(GetProcessHeap(), 0, old);
    if (g_ready) track(p, size);
    return p;
}

void free(void *p) {
    if (!p) return;
    if (g_ready) untrack(p);
    HeapFree(GetProcessHeap(), 0, p);
}

static void report(void) {
    g_ready = 0;
    if (g_live == 0) {
        fprintf(stderr, "LEAKCHECK-WIN: clean (0 live blocks)\n");
        fflush(stderr);
        return;
    }
    int live = g_live;
    size_t total = 0;
    fprintf(stderr, "LEAKCHECK-WIN: FAILED, %d live block(s)\n", live);
    for (int i = 0; i < live && i < 20; i++) {
        fprintf(stderr, "  leaked %zu byte(s) at %p\n", g_size[i], g_ptr[i]);
        total += g_size[i];
    }
    fprintf(stderr, "LEAKCHECK-WIN: at least %zu byte(s) still allocated at exit\n", total);
    fflush(stderr);
    _Exit(1);
}

__attribute__((constructor)) static void leakcheck_start(void) {
    InitializeCriticalSection(&g_lock);
    g_lock_ready = 1;
    g_ready = 1;
    atexit(report);
}
