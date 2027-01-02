#ifndef VELA_RT_H
#define VELA_RT_H

/* Generated Vela names never contain __, preventing collisions with vela__rt__*. */

#ifndef _POSIX_C_SOURCE
#define _POSIX_C_SOURCE 200809L
#endif
#ifndef _DEFAULT_SOURCE
#define _DEFAULT_SOURCE
#endif
#if defined(__linux__) && !defined(_GNU_SOURCE)
#define _GNU_SOURCE
#endif
#if defined(__APPLE__) && !defined(_DARWIN_C_SOURCE)
#define _DARWIN_C_SOURCE
#endif

#ifdef VELA_RT_SELECTIVE
#  ifndef VELA_RT_NEED_SAFEBLOCKS
#    define VELA_RT_NEED_SAFEBLOCKS 0
#  endif
#  ifndef VELA_RT_NEED_FILES
#    define VELA_RT_NEED_FILES 0
#  endif
#  ifndef VELA_RT_NEED_INT512
#    define VELA_RT_NEED_INT512 0
#  endif
#  ifndef VELA_RT_NEED_SOCKETS
#    define VELA_RT_NEED_SOCKETS 0
#  endif
#  ifndef VELA_RT_NEED_TEXT_EXTRA
#    define VELA_RT_NEED_TEXT_EXTRA 0
#  endif
#  ifndef VELA_RT_NEED_SYS
#    define VELA_RT_NEED_SYS 0
#  endif
#  ifndef VELA_RT_NEED_TIME
#    define VELA_RT_NEED_TIME 0
#  endif
#  ifndef VELA_RT_NEED_RANDOM
#    define VELA_RT_NEED_RANDOM 0
#  endif
#  ifndef VELA_RT_NEED_GUI
#    define VELA_RT_NEED_GUI 0
#  endif
#  ifndef VELA_RT_NEED_SCHED
#    define VELA_RT_NEED_SCHED 0
#  endif
#else
#  ifndef VELA_RT_NEED_SAFEBLOCKS
#    define VELA_RT_NEED_SAFEBLOCKS 1
#  endif
#  ifndef VELA_RT_NEED_FILES
#    define VELA_RT_NEED_FILES 1
#  endif
#  ifndef VELA_RT_NEED_INT512
#    define VELA_RT_NEED_INT512 1
#  endif
#  ifndef VELA_RT_NEED_SOCKETS
#    define VELA_RT_NEED_SOCKETS 1
#  endif
#  ifndef VELA_RT_NEED_TEXT_EXTRA
#    define VELA_RT_NEED_TEXT_EXTRA 1
#  endif
#  ifndef VELA_RT_NEED_SYS
#    define VELA_RT_NEED_SYS 1
#  endif
#  ifndef VELA_RT_NEED_TIME
#    define VELA_RT_NEED_TIME 1
#  endif
#  ifndef VELA_RT_NEED_RANDOM
#    define VELA_RT_NEED_RANDOM 1
#  endif
#  ifndef VELA_RT_NEED_GUI
#    define VELA_RT_NEED_GUI 1
#  endif
#  ifndef VELA_RT_NEED_SCHED
#    define VELA_RT_NEED_SCHED 1
#  endif
#endif

#include <stddef.h>
#include <stdint.h>
#include <limits.h>
#include <stdbool.h>
#include <errno.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <math.h>
#include <time.h>
#if VELA_RT_NEED_SOCKETS
#include <sys/types.h>
#include <sys/socket.h>
#include <sys/time.h>
#include <sys/uio.h>
#include <netinet/in.h>
#include <netinet/tcp.h>
#include <arpa/inet.h>
#include <fcntl.h>
#endif
#if VELA_RT_NEED_SAFEBLOCKS || VELA_RT_NEED_SOCKETS || VELA_RT_NEED_SYS || VELA_RT_NEED_GUI || VELA_RT_NEED_SCHED
#include <unistd.h>
#endif
#if VELA_RT_NEED_SOCKETS || VELA_RT_NEED_GUI
#include <poll.h>
#endif
#if VELA_RT_NEED_SAFEBLOCKS || VELA_RT_NEED_SOCKETS || VELA_RT_NEED_FILES || VELA_RT_NEED_SCHED
#include <sched.h>
#endif
#include <pthread.h>
#include <stdatomic.h>

#if VELA_RT_NEED_GUI && defined(__has_include)
#  if __has_include(<dlfcn.h>)
#    include <dlfcn.h>
#    define VELA_HAS_DLFCN 1
#  endif
#endif

#ifndef VELA_HAS_DLFCN
#  define VELA_HAS_DLFCN 0
#endif

/* Channels and safelocks use kernel futexes on Linux when the headers expose them;
   every other platform keeps a portable pthread condition-variable/rwlock fallback. */
#if (VELA_RT_NEED_SAFEBLOCKS || VELA_RT_NEED_SCHED) && defined(__linux__) && defined(__has_include) && !defined(VELA_RT_DISABLE_FUTEX)
#  if __has_include(<linux/futex.h>) && __has_include(<sys/syscall.h>)
#    include <linux/futex.h>
#    include <sys/syscall.h>
#    define VELA_RT_HAVE_FUTEX 1
#  endif
#endif

#ifndef VELA_RT_HAVE_FUTEX
#  define VELA_RT_HAVE_FUTEX 0
#endif

/* Poll uses Linux epoll when available for O(ready) C10K scaling; every
   other platform keeps a portable dynamic poll() fallback. */
#if VELA_RT_NEED_SOCKETS && defined(__linux__) && defined(__has_include) && !defined(VELA_RT_DISABLE_EPOLL)
#  if __has_include(<sys/epoll.h>)
#    include <sys/epoll.h>
#    define VELA_RT_HAVE_EPOLL 1
#  endif
#endif

#ifndef VELA_RT_HAVE_EPOLL
#  define VELA_RT_HAVE_EPOLL 0
#endif

static inline void vela__rt__show_line(void) {
    putchar('\n');
}

/* Suppresses unused-function warnings on generated static inline helpers. */
#if defined(__GNUC__) || defined(__clang__)
#define VELA__RT__MAYBE_UNUSED __attribute__((unused))
#define VELA__RT__UNLIKELY(x) __builtin_expect(!!(x), 0)
#define VELA__RT__COLD __attribute__((noinline, cold))
#else
#define VELA__RT__MAYBE_UNUSED
#define VELA__RT__UNLIKELY(x) (x)
#define VELA__RT__COLD
#endif

VELA__RT__MAYBE_UNUSED static size_t vela__rt__fmt_u64(char* out, uint64_t x);
VELA__RT__MAYBE_UNUSED static size_t vela__rt__fmt_i64(char* out, int64_t x);

static inline void vela__rt__write_int(int64_t x) {
    char buf[24];
    size_t n = vela__rt__fmt_i64(buf, x);
    (void)fwrite(buf, 1, n, stdout);
}

static inline void vela__rt__show_int(int64_t x) {
    vela__rt__write_int(x);
    vela__rt__show_line();
}

static inline void vela__rt__write_uint(uint64_t x) {
    char buf[24];
    size_t n = vela__rt__fmt_u64(buf, x);
    (void)fwrite(buf, 1, n, stdout);
}

static inline void vela__rt__show_uint(uint64_t x) {
    vela__rt__write_uint(x);
    vela__rt__show_line();
}

static inline void vela__rt__write_float(double x) {
    /* C libraries print a NaN's sign inconsistently (`-nan` or `nan`). */
    if (isnan(x)) {
        fputs("nan", stdout);
        return;
    }
    printf("%g", x);
}

static inline void vela__rt__show_float(double x) {
    vela__rt__write_float(x);
    vela__rt__show_line();
}

static inline void vela__rt__write_bool(bool x) {
    fputs(x ? "true" : "false", stdout);
}

static inline void vela__rt__show_bool(bool x) {
    vela__rt__write_bool(x);
    vela__rt__show_line();
}

/* Bytes without a trailing '\0'; interior '\0' bytes are preserved in len. */
typedef struct vela__rt__text {
    const char* bytes;
    int64_t len;
} vela__rt__text;

#define VELA__RT__TEXT(literal) ((vela__rt__text){ (literal), (int64_t)sizeof(literal) - 1 })

static inline void vela__rt__write_text(vela__rt__text x) {
    if (x.len > 0) {
        fwrite(x.bytes, 1, (size_t)x.len, stdout);
    }
}

static inline void vela__rt__show_text(vela__rt__text x) {
    vela__rt__write_text(x);
    vela__rt__show_line();
}

static inline void vela__rt__write_char(uint8_t c) {
    putchar(c);
}

static inline void vela__rt__show_char(uint8_t c) {
    vela__rt__write_char(c);
    vela__rt__show_line();
}

static inline bool vela__rt__text_eq(vela__rt__text a, vela__rt__text b) {
    return a.len == b.len && (a.len == 0 || memcmp(a.bytes, b.bytes, (size_t)a.len) == 0);
}

/* Unsigned byte order matches Unicode code point order for UTF-8. */
static inline int vela__rt__text_order(vela__rt__text a, vela__rt__text b) {
    int64_t shorter = a.len < b.len ? a.len : b.len;
    int order = shorter == 0 ? 0 : memcmp(a.bytes, b.bytes, (size_t)shorter);
    if (order != 0) {
        return order;
    }
    return (a.len > b.len) - (a.len < b.len);
}

static inline void vela__rt__decorator_failed(const char* decorator, const char* task, vela__rt__text error, bool stops) {
    fflush(stdout);
    fprintf(stderr, "vela: decorator '%s' failed on task '%s'%s: ", decorator, task, stops ? "" : ", and the program goes on");
    /* fwrite preserves interior '\0' bytes. */
    fwrite(error.bytes, 1, (size_t)error.len, stderr);
    fputc('\n', stderr);
    if (stops) {
        abort();
    }
}

VELA__RT__MAYBE_UNUSED VELA__RT__COLD static _Noreturn void vela__rt__int_trap(const char* what, const char* at) {
    fflush(stdout);
    fprintf(stderr, "vela: %s at %s\n", what, at);
    abort();
}

VELA__RT__MAYBE_UNUSED VELA__RT__COLD static _Noreturn void vela__rt__fatal_msg(const char* msg) {
    fflush(stdout);
    fputs(msg, stderr);
    abort();
}

VELA__RT__MAYBE_UNUSED VELA__RT__COLD static _Noreturn void vela__rt__assert_failed(
    const char* at,
    const char* cond,
    vela__rt__text msg,
    int negated
) {
    fflush(stdout);
    if (msg.len > 0 && msg.bytes != NULL) {
        if (negated) {
            fprintf(stderr, "vela: assertion failed at %s: !assert %s (message: %.*s)\n", at, cond, (int)msg.len, msg.bytes);
        } else {
            fprintf(stderr, "vela: assertion failed at %s: assert %s (message: %.*s)\n", at, cond, (int)msg.len, msg.bytes);
        }
    } else {
        if (negated) {
            fprintf(stderr, "vela: assertion failed at %s: !assert %s\n", at, cond);
        } else {
            fprintf(stderr, "vela: assertion failed at %s: assert %s\n", at, cond);
        }
    }
    abort();
}

static inline int64_t vela__rt__i64_from_u64(uint64_t u) {
    if (u <= (uint64_t)INT64_MAX) {
        return (int64_t)u;
    }
    uint64_t neg = (uint64_t)0 - u;
    if (neg == (uint64_t)INT64_MAX + 1u) {
        return INT64_MIN;
    }
    return -(int64_t)neg;
}

static inline bool vela__rt__range_has(int64_t cur, int64_t end, int64_t step, bool inclusive) {
    if (step > 0) {
        return inclusive ? (cur <= end) : (cur < end);
    }
    return inclusive ? (cur >= end) : (cur > end);
}

static inline bool vela__rt__range_step(int64_t* cur, int64_t end, int64_t step, bool inclusive) {
    if (step > 0) {
        if (inclusive ? (*cur > end) : (*cur >= end)) {
            return false;
        }
        uint64_t rem = (uint64_t)end - (uint64_t)(*cur);
        uint64_t mag = (uint64_t)step;
        if (inclusive ? (rem < mag) : (rem <= mag)) {
            return false;
        }
        *cur = vela__rt__i64_from_u64((uint64_t)(*cur) + mag);
        return true;
    }
    if (inclusive ? (*cur < end) : (*cur <= end)) {
        return false;
    }
    uint64_t rem = (uint64_t)(*cur) - (uint64_t)end;
    uint64_t mag = (uint64_t)0 - (uint64_t)step;
    if (inclusive ? (rem < mag) : (rem <= mag)) {
        return false;
    }
    *cur = vela__rt__i64_from_u64((uint64_t)(*cur) - mag);
    return true;
}

#if defined(__GNUC__) && !defined(VELA__RT__PORTABLE_ARITHMETIC)
#define VELA__RT__OVERFLOW_BUILTINS 1
#else
#define VELA__RT__OVERFLOW_BUILTINS 0
#endif

static inline bool vela__rt__add_overflows(int64_t a, int64_t b, int64_t* r) {
#if VELA__RT__OVERFLOW_BUILTINS
    return __builtin_add_overflow(a, b, r);
#else
    if ((b > 0 && a > INT64_MAX - b) || (b < 0 && a < INT64_MIN - b)) {
        return true;
    }
    *r = a + b;
    return false;
#endif
}

static inline bool vela__rt__sub_overflows(int64_t a, int64_t b, int64_t* r) {
#if VELA__RT__OVERFLOW_BUILTINS
    return __builtin_sub_overflow(a, b, r);
#else
    if ((b < 0 && a > INT64_MAX + b) || (b > 0 && a < INT64_MIN + b)) {
        return true;
    }
    *r = a - b;
    return false;
#endif
}

static inline bool vela__rt__mul_overflows(int64_t a, int64_t b, int64_t* r) {
#if VELA__RT__OVERFLOW_BUILTINS
    return __builtin_mul_overflow(a, b, r);
#else
    bool overflows;
    if (a > 0) {
        overflows = b > 0 ? a > INT64_MAX / b : b < INT64_MIN / a;
    } else if (a < 0) {
        overflows = b > 0 ? a < INT64_MIN / b : b < 0 && a < INT64_MAX / b;
    } else {
        overflows = false;
    }
    if (overflows) {
        return true;
    }
    *r = a * b;
    return false;
#endif
}

static inline int64_t vela__rt__add(int64_t a, int64_t b, const char* at) {
    int64_t r;
    if (VELA__RT__UNLIKELY(vela__rt__add_overflows(a, b, &r))) {
        vela__rt__int_trap("integer overflow", at);
    }
    return r;
}

static inline int64_t vela__rt__sub(int64_t a, int64_t b, const char* at) {
    int64_t r;
    if (VELA__RT__UNLIKELY(vela__rt__sub_overflows(a, b, &r))) {
        vela__rt__int_trap("integer overflow", at);
    }
    return r;
}

static inline int64_t vela__rt__mul(int64_t a, int64_t b, const char* at) {
    int64_t r;
    if (VELA__RT__UNLIKELY(vela__rt__mul_overflows(a, b, &r))) {
        vela__rt__int_trap("integer overflow", at);
    }
    return r;
}

/* INT64_MIN / -1 is the only signed division quotient that overflows int64_t. */
static inline int64_t vela__rt__div(int64_t a, int64_t b, const char* at) {
    if (VELA__RT__UNLIKELY(b == 0)) {
        vela__rt__int_trap("division by zero", at);
    }
    if (VELA__RT__UNLIKELY(b == -1 && a == INT64_MIN)) {
        vela__rt__int_trap("integer overflow", at);
    }
    return a / b;
}

/* INT64_MIN % -1 is UB in C even though the true mathematical remainder is 0. */
static inline int64_t vela__rt__mod(int64_t a, int64_t b, const char* at) {
    if (VELA__RT__UNLIKELY(b == 0)) {
        vela__rt__int_trap("remainder of division by zero", at);
    }
    if (VELA__RT__UNLIKELY(b == -1)) {
        return 0;
    }
    return a % b;
}

static inline int64_t vela__rt__neg(int64_t a, const char* at) {
    if (VELA__RT__UNLIKELY(a == INT64_MIN)) {
        vela__rt__int_trap("integer overflow", at);
    }
    return -a;
}

/* Special-case bases 2, 10, and e for exact results without log(x)/log(base) drift. */
static inline double vela__rt__math_log(double x, double base) {
    if (base == 2.0) {
        return log2(x);
    }
    if (base == 10.0) {
        return log10(x);
    }
    if (base == 2.718281828459045) {
        return log(x);
    }
    return log(x) / log(base);
}

static inline bool vela__rt__math_is_nan(double x) {
    return isnan(x) != 0;
}

static inline bool vela__rt__math_is_inf(double x) {
    return isinf(x) != 0;
}

static inline bool vela__rt__math_is_finite(double x) {
    return isfinite(x) != 0;
}

/* Correctly rounded `x ** 0.5` preserving C11 `pow(x, 0.5)` special values, errno, and FE_INVALID without calling `pow`.
 * Adding `+ 0.0` folds `-0.0` to `+0.0` branchlessly in the default round-to-nearest-even mode (no `fesetround` in Vela). */
static inline double vela__rt__sqrt_half(double x) {
    if (x == -(double)INFINITY) {
        return (double)INFINITY;
    }
    return sqrt(x) + 0.0;
}

static inline float vela__rt__sqrt_half_f32(float x) {
    if (x == -INFINITY) {
        return INFINITY;
    }
    return sqrtf(x) + 0.0f;
}

/* Exact IEEE 754 `x ** 2.0`: matches `pow(x, 2.0)` on finite values, signed zero, infinities, and NaN. */
static inline double vela__rt__sq(double x) {
    return x * x;
}

static inline float vela__rt__sq_f32(float x) {
    return x * x;
}

/* Any squaring overflow means the final power would overflow too. */
static inline int64_t vela__rt__pow(int64_t a, int64_t b, const char* at) {
    int64_t result = 1;
    while (b > 0) {
        if (b & 1) {
            result = vela__rt__mul(result, a, at);
        }
        b >>= 1;
        if (b > 0) {
            a = vela__rt__mul(a, a, at);
        }
    }
    return result;
}

static inline uint8_t vela__rt__unit_pow(uint8_t a, uint8_t b, const char* at) {
    int64_t result = 1;
    for (unsigned i = 0; i < b; i++) {
        result *= a;
        if (VELA__RT__UNLIKELY(result > 255)) {
            char written[64];
            snprintf(written, sizeof written, "%u ** %u does not fit in a unit", (unsigned)a, (unsigned)b);
            vela__rt__int_trap(written, at);
        }
    }
    return (uint8_t)result;
}

/* Computed in int64_t so intermediate unit arithmetic cannot wrap silently. */
static inline uint8_t vela__rt__unit_of(int64_t x, const char* at) {
    if (VELA__RT__UNLIKELY(x < 0 || x > 255)) {
        char written[64];
        snprintf(written, sizeof written, "%lld does not fit in a unit", (long long)x);
        vela__rt__int_trap(written, at);
    }
    return (uint8_t)x;
}

static inline uint8_t vela__rt__char_of(int64_t x, const char* at) {
    if (VELA__RT__UNLIKELY(x < 0 || x > 255)) {
        char written[64];
        snprintf(written, sizeof written, "%lld does not fit in a char", (long long)x);
        vela__rt__int_trap(written, at);
    }
    return (uint8_t)x;
}

static inline int8_t vela__rt__int8_of(int64_t x, const char* at) {
    if (VELA__RT__UNLIKELY(x < -128 || x > 127)) {
        char written[64];
        snprintf(written, sizeof written, "%lld does not fit in an int8", (long long)x);
        vela__rt__int_trap(written, at);
    }
    return (int8_t)x;
}

static inline int16_t vela__rt__int16_of(int64_t x, const char* at) {
    if (VELA__RT__UNLIKELY(x < -32768 || x > 32767)) {
        char written[64];
        snprintf(written, sizeof written, "%lld does not fit in an int16", (long long)x);
        vela__rt__int_trap(written, at);
    }
    return (int16_t)x;
}

static inline int32_t vela__rt__int32_of(int64_t x, const char* at) {
    if (VELA__RT__UNLIKELY(x < -2147483648LL || x > 2147483647LL)) {
        char written[64];
        snprintf(written, sizeof written, "%lld does not fit in an int32", (long long)x);
        vela__rt__int_trap(written, at);
    }
    return (int32_t)x;
}

static inline uint16_t vela__rt__uint16_of(int64_t x, const char* at) {
    if (VELA__RT__UNLIKELY(x < 0 || x > 65535)) {
        char written[64];
        snprintf(written, sizeof written, "%lld does not fit in a uint16", (long long)x);
        vela__rt__int_trap(written, at);
    }
    return (uint16_t)x;
}

static inline uint32_t vela__rt__uint32_of(int64_t x, const char* at) {
    if (VELA__RT__UNLIKELY(x < 0 || x > 4294967295LL)) {
        char written[64];
        snprintf(written, sizeof written, "%lld does not fit in a uint32", (long long)x);
        vela__rt__int_trap(written, at);
    }
    return (uint32_t)x;
}

static inline uint64_t vela__rt__uint64_of(int64_t x, const char* at) {
    if (VELA__RT__UNLIKELY(x < 0)) {
        char written[64];
        snprintf(written, sizeof written, "%lld does not fit in a uint64", (long long)x);
        vela__rt__int_trap(written, at);
    }
    return (uint64_t)x;
}

static inline int64_t vela__rt__int_of_uint(uint64_t x, const char* at) {
    if (VELA__RT__UNLIKELY(x > (uint64_t)INT64_MAX)) {
        char written[64];
        snprintf(written, sizeof written, "%llu does not fit in an int", (unsigned long long)x);
        vela__rt__int_trap(written, at);
    }
    return (int64_t)x;
}

static inline uint64_t vela__rt__uint_add(uint64_t a, uint64_t b, const char* at) {
    if (VELA__RT__UNLIKELY(a > UINT64_MAX - b)) {
        vela__rt__int_trap("integer overflow", at);
    }
    return a + b;
}

static inline uint64_t vela__rt__uint_sub(uint64_t a, uint64_t b, const char* at) {
    if (VELA__RT__UNLIKELY(b > a)) {
        vela__rt__int_trap("integer overflow", at);
    }
    return a - b;
}

static inline uint64_t vela__rt__uint_mul(uint64_t a, uint64_t b, const char* at) {
    if (VELA__RT__UNLIKELY(a != 0 && b > UINT64_MAX / a)) {
        vela__rt__int_trap("integer overflow", at);
    }
    return a * b;
}

static inline uint64_t vela__rt__uint_div(uint64_t a, uint64_t b, const char* at) {
    if (VELA__RT__UNLIKELY(b == 0)) {
        vela__rt__int_trap("division by zero", at);
    }
    return a / b;
}

static inline uint64_t vela__rt__uint_mod(uint64_t a, uint64_t b, const char* at) {
    if (VELA__RT__UNLIKELY(b == 0)) {
        vela__rt__int_trap("remainder of division by zero", at);
    }
    return a % b;
}

static inline uint64_t vela__rt__uint_pow(uint64_t a, uint64_t b, const char* at) {
    uint64_t result = 1;
    while (b > 0) {
        if (b & 1) {
            result = vela__rt__uint_mul(result, a, at);
        }
        b >>= 1;
        if (b > 0) {
            a = vela__rt__uint_mul(a, a, at);
        }
    }
    return result;
}

static inline double vela__rt__fmod(double a, double b) {
    return fmod(a, b);
}

static inline int64_t vela__rt__shl_signed_u(int64_t x, uint64_t amt, int bits, const char* at) {
    if (VELA__RT__UNLIKELY(amt >= (uint64_t)bits)) {
        vela__rt__int_trap("shift count out of range", at);
    }
    uint64_t u = (uint64_t)x << (unsigned)amt;
    if (bits == 64) {
        return vela__rt__i64_from_u64(u);
    }
    uint64_t m = (UINT64_C(1) << bits) - 1u;
    u &= m;
    uint64_t sign = UINT64_C(1) << (bits - 1);
    return (u & sign) ? vela__rt__i64_from_u64(u | ~m) : (int64_t)u;
}

static inline int64_t vela__rt__shl_signed(int64_t x, int64_t amt, int bits, const char* at) {
    if (VELA__RT__UNLIKELY(amt < 0 || amt >= (int64_t)bits)) {
        vela__rt__int_trap("shift count out of range", at);
    }
    return vela__rt__shl_signed_u(x, (uint64_t)amt, bits, at);
}

static inline int64_t vela__rt__shr_signed_u(int64_t x, uint64_t amt, int bits, const char* at) {
    if (VELA__RT__UNLIKELY(amt >= (uint64_t)bits)) {
        vela__rt__int_trap("shift count out of range", at);
    }
    if (x < 0) {
        uint64_t inv = (~(uint64_t)x) >> (unsigned)amt;
        return vela__rt__i64_from_u64(~inv);
    }
    return (int64_t)((uint64_t)x >> (unsigned)amt);
}

static inline int64_t vela__rt__shr_signed(int64_t x, int64_t amt, int bits, const char* at) {
    if (VELA__RT__UNLIKELY(amt < 0 || amt >= (int64_t)bits)) {
        vela__rt__int_trap("shift count out of range", at);
    }
    return vela__rt__shr_signed_u(x, (uint64_t)amt, bits, at);
}

static inline uint64_t vela__rt__shl_unsigned_u(uint64_t x, uint64_t amt, int bits, const char* at) {
    if (VELA__RT__UNLIKELY(amt >= (uint64_t)bits)) {
        vela__rt__int_trap("shift count out of range", at);
    }
    uint64_t u = x << (unsigned)amt;
    if (bits < 64) {
        u &= (UINT64_C(1) << bits) - 1u;
    }
    return u;
}

static inline uint64_t vela__rt__shl_unsigned(uint64_t x, int64_t amt, int bits, const char* at) {
    if (VELA__RT__UNLIKELY(amt < 0 || amt >= (int64_t)bits)) {
        vela__rt__int_trap("shift count out of range", at);
    }
    return vela__rt__shl_unsigned_u(x, (uint64_t)amt, bits, at);
}

static inline uint64_t vela__rt__shr_unsigned_u(uint64_t x, uint64_t amt, int bits, const char* at) {
    if (VELA__RT__UNLIKELY(amt >= (uint64_t)bits)) {
        vela__rt__int_trap("shift count out of range", at);
    }
    if (bits < 64) {
        x &= (UINT64_C(1) << bits) - 1u;
    }
    return x >> (unsigned)amt;
}

static inline uint64_t vela__rt__shr_unsigned(uint64_t x, int64_t amt, int bits, const char* at) {
    if (VELA__RT__UNLIKELY(amt < 0 || amt >= (int64_t)bits)) {
        vela__rt__int_trap("shift count out of range", at);
    }
    return vela__rt__shr_unsigned_u(x, (uint64_t)amt, bits, at);
}

/* (double)INT64_MIN == -2^63 is exact in IEEE 754; +2^63 is the first out-of-range double, and NaN fails both bounds. */
static inline int64_t vela__rt__int_of_float(double x, const char* at) {
    if (VELA__RT__UNLIKELY(isnan(x))) {
        vela__rt__int_trap("nan cannot become an int", at);
    }
    if (VELA__RT__UNLIKELY(!(x >= (double)INT64_MIN && x < -(double)INT64_MIN))) {
        char written[64];
        snprintf(written, sizeof written, "%g does not fit in an int", x);
        vela__rt__int_trap(written, at);
    }
    return (int64_t)x;
}

enum vela__rt__read {
    VELA__RT__READ_OK = 0,
    VELA__RT__READ_NOT_A_NUMBER = 1,
    VELA__RT__READ_TOO_LARGE = 2,
    VELA__RT__READ_ENDED = 3,
};

static inline int vela__rt__int_of_text(vela__rt__text t, int64_t* value) {
    size_t len = t.len < 0 ? 0 : (size_t)t.len;
    size_t i = 0;
    bool negative = len > 0 && t.bytes[0] == '-';
    if (negative) {
        i = 1;
    }
    if (i >= len) {
        return VELA__RT__READ_NOT_A_NUMBER;
    }
    /* Accumulate magnitude unsigned so INT64_MIN parses without signed overflow. */
    const uint64_t smallest = (uint64_t)INT64_MAX + 1u;
    uint64_t limit = negative ? smallest : (uint64_t)INT64_MAX;
    uint64_t base = 10u;
    if (len - i > 2 && t.bytes[i] == '0') {
        switch (t.bytes[i + 1]) {
        case 'x': base = 16u; break;
        case 'o': base = 8u; break;
        case 'b': base = 2u; break;
        default: break;
        }
        if (base != 10u) {
            i += 2;
        }
    }
    uint64_t digits = 0;
    for (; i < len; i++) {
        unsigned char c = (unsigned char)t.bytes[i];
        uint64_t digit = base;
        if (c >= '0' && c <= '9') {
            digit = (uint64_t)(c - '0');
        } else if (c >= 'a' && c <= 'f') {
            digit = (uint64_t)(c - 'a') + 10u;
        } else if (c >= 'A' && c <= 'F') {
            digit = (uint64_t)(c - 'A') + 10u;
        }
        if (digit >= base) {
            return VELA__RT__READ_NOT_A_NUMBER;
        }
        if (digits > (limit - digit) / base) {
            return VELA__RT__READ_TOO_LARGE;
        }
        digits = digits * base + digit;
    }
    *value = digits == smallest ? INT64_MIN : (negative ? -(int64_t)digits : (int64_t)digits);
    return VELA__RT__READ_OK;
}

/* Bounds stack-buffered digits far beyond double's ~17 significant digits. */
#define VELA__RT__READ_DIGITS 400

static inline int vela__rt__float_of_text(vela__rt__text t, double* value) {
    size_t len = t.len < 0 ? 0 : (size_t)t.len;
    size_t i = 0;
    bool negative = len > 0 && t.bytes[0] == '-';
    if (negative) {
        i = 1;
    }
    char digits[VELA__RT__READ_DIGITS];
    size_t kept = 0;
    size_t dropped = 0;
    size_t whole = 0;
    size_t fraction = 0;
    bool dot = false;
    for (; i < len; i++) {
        unsigned char c = (unsigned char)t.bytes[i];
        if (c == '.') {
            if (dot) {
                return VELA__RT__READ_NOT_A_NUMBER;
            }
            dot = true;
            continue;
        }
        if (c < '0' || c > '9') {
            return VELA__RT__READ_NOT_A_NUMBER;
        }
        if (dot) {
            fraction++;
        } else {
            whole++;
        }
        if (kept == 0 && c == '0') {
            continue;
        }
        if (kept < VELA__RT__READ_DIGITS) {
            digits[kept++] = (char)c;
        } else {
            dropped++;
        }
    }
    if (whole == 0 || (dot && fraction == 0)) {
        return VELA__RT__READ_NOT_A_NUMBER;
    }
    if (kept == 0) {
        *value = negative ? -0.0 : 0.0;
        return VELA__RT__READ_OK;
    }
    /* Balance truncated significant digits against fractional digit count. */
    long exponent = (long)dropped - (long)fraction;
    char written[VELA__RT__READ_DIGITS + 32];
    int size = snprintf(written, sizeof written, "%s%.*se%ld", negative ? "-" : "", (int)kept, digits, exponent);
    if (size < 0 || (size_t)size >= sizeof written) {
        return VELA__RT__READ_NOT_A_NUMBER;
    }
    char* after = NULL;
    double read = strtod(written, &after);
    if (after != written + size) {
        return VELA__RT__READ_NOT_A_NUMBER;
    }
    if (isinf(read)) {
        return VELA__RT__READ_TOO_LARGE;
    }
    *value = read;
    return VELA__RT__READ_OK;
}

typedef struct vela__rt__chunk {
    struct vela__rt__chunk* previous;
    size_t size;
    size_t used;
    /* Aligned for any type, so the first allocation needs no padding. */
    _Alignas(max_align_t) unsigned char data[];
} vela__rt__chunk;

/* Region-allocated cleanup hooks, invoked in reverse order before chunks are freed. */
typedef struct vela__rt__closer {
    struct vela__rt__closer* next;
    int64_t handle;
    void (*close_fn)(int64_t handle);
} vela__rt__closer;

/* Commit cancellation stub when the scheduler/channel runtime is not compiled in. */
#if !VELA_RT_NEED_SCHED
static inline bool vela__rt__commit_is_cancelled(void) {
    return false;
}
#endif

#if VELA_RT_NEED_SAFEBLOCKS
typedef enum vela__rt__lock_err {
    VELA__RT__LOCK_OK = 0,
    VELA__RT__LOCK_TIMED_OUT = 1,
    VELA__RT__LOCK_CANCELLED = 2,
    VELA__RT__LOCK_POISONED = 3
} vela__rt__lock_err_t;

#if VELA_RT_HAVE_FUTEX && defined(FUTEX_WAIT_BITSET_PRIVATE) && defined(FUTEX_BITSET_MATCH_ANY)
#  define VELA_RT_HAVE_FUTEX_RWLOCK 1
#else
#  define VELA_RT_HAVE_FUTEX_RWLOCK 0
#endif

#if VELA_RT_HAVE_FUTEX_RWLOCK
/* Compact 8-byte atomic + Linux futex rwlock (writer-preferring on contention,
   reentrant-read safe, poison bit packed into bit 31). */
#define VELA__RT__RW_READ_MASK        UINT32_C(0x1fffffff)
#define VELA__RT__RW_MAX_READERS      UINT32_C(0x1ffffffe)
#define VELA__RT__RW_WRITE_LOCKED     UINT32_C(0x1fffffff)
#define VELA__RT__RW_READERS_WAITING  UINT32_C(0x20000000)
#define VELA__RT__RW_WRITERS_WAITING  UINT32_C(0x40000000)
#define VELA__RT__RW_POISONED         UINT32_C(0x80000000)

typedef struct vela__rt__safelock {
    _Atomic uint32_t state;
    _Atomic uint32_t writer_notify;
} vela__rt__safelock_t;
#else
typedef struct vela__rt__safelock {
    pthread_rwlock_t rw;
    _Atomic bool poisoned;
} vela__rt__safelock_t;
#endif

typedef struct vela__rt__safelock_req {
    vela__rt__safelock_t* lock;
    bool write;
    bool acquired;
    bool is_region;
} vela__rt__safelock_req_t;

typedef struct vela__rt__held_entry {
    vela__rt__safelock_t* lock;
    bool write;
    bool is_region;
} vela__rt__held_entry_t;

typedef struct vela__rt__held_locks {
    vela__rt__held_entry_t* heap_items;
    size_t len;
    size_t cap;
    vela__rt__held_entry_t inline_buf[16];
} vela__rt__held_locks_t;

static pthread_once_t vela__rt__held_locks_once = PTHREAD_ONCE_INIT;
static pthread_key_t vela__rt__held_locks_key;

static inline void vela__rt__held_locks_free(void* ptr) {
    free(ptr);
}

static inline void vela__rt__held_locks_init_key(void) {
    (void)pthread_key_create(&vela__rt__held_locks_key, vela__rt__held_locks_free);
}

#if VELA_RT_NEED_SCHED
static inline bool vela__rt__commit_is_cancelled(void);
#endif

static inline vela__rt__held_locks_t* vela__rt__held_locks(void) {
    static _Thread_local vela__rt__held_locks_t held;
    return &held;
}

static inline vela__rt__held_entry_t* vela__rt__held_items(vela__rt__held_locks_t* h) {
    return h->heap_items != NULL ? h->heap_items : h->inline_buf;
}

static inline bool vela__rt__thread_lock_state_in(
    vela__rt__held_locks_t* h,
    vela__rt__safelock_t* lk,
    bool* held_write,
    bool* held_region
) {
    size_t len = h->len;
    if (len == 0) {
        if (held_write != NULL) {
            *held_write = false;
        }
        if (held_region != NULL) {
            *held_region = false;
        }
        return false;
    }
    vela__rt__held_entry_t* items = vela__rt__held_items(h);
    bool found = false;
    bool any_write = false;
    bool any_region = false;
    for (size_t i = 0; i < len; i++) {
        if (items[i].lock == lk) {
            found = true;
            if (items[i].write) {
                any_write = true;
            }
            if (items[i].is_region) {
                any_region = true;
            }
        }
    }
    if (held_write != NULL) {
        *held_write = any_write;
    }
    if (held_region != NULL) {
        *held_region = any_region;
    }
    return found;
}

static inline bool vela__rt__thread_lock_state(
    vela__rt__safelock_t* lk,
    bool* held_write,
    bool* held_region
) {
    return vela__rt__thread_lock_state_in(vela__rt__held_locks(), lk, held_write, held_region);
}

static inline void vela__rt__thread_push_lock_in(
    vela__rt__held_locks_t* h,
    vela__rt__safelock_t* lk,
    bool write,
    bool is_region
) {
    size_t inline_cap = sizeof(h->inline_buf) / sizeof(h->inline_buf[0]);
    size_t cap = h->heap_items != NULL ? h->cap : inline_cap;
    if (h->len == cap) {
        size_t new_cap = cap * 2;
        if (h->heap_items == NULL) {
            vela__rt__held_entry_t* buf = malloc(new_cap * sizeof(vela__rt__held_entry_t));
            if (VELA__RT__UNLIKELY(buf == NULL)) {
                vela__rt__fatal_msg("vela: out of memory tracking held locks\n");
            }
            memcpy(buf, h->inline_buf, h->len * sizeof(vela__rt__held_entry_t));
            h->heap_items = buf;
            (void)pthread_once(&vela__rt__held_locks_once, vela__rt__held_locks_init_key);
            (void)pthread_setspecific(vela__rt__held_locks_key, buf);
        } else {
            vela__rt__held_entry_t* buf = realloc(h->heap_items, new_cap * sizeof(vela__rt__held_entry_t));
            if (VELA__RT__UNLIKELY(buf == NULL)) {
                vela__rt__fatal_msg("vela: out of memory tracking held locks\n");
            }
            h->heap_items = buf;
            (void)pthread_setspecific(vela__rt__held_locks_key, buf);
        }
        h->cap = new_cap;
    }
    vela__rt__held_entry_t* items = vela__rt__held_items(h);
    items[h->len].lock = lk;
    items[h->len].write = write;
    items[h->len].is_region = is_region;
    h->len++;
}

static inline void vela__rt__thread_push_lock(vela__rt__safelock_t* lk, bool write, bool is_region) {
    vela__rt__thread_push_lock_in(vela__rt__held_locks(), lk, write, is_region);
}

/* Removes one entry for lk, preferring the LIFO top-of-stack slot, and returns its write flag. */
static inline bool vela__rt__thread_remove_lock_in(
    vela__rt__held_locks_t* h,
    vela__rt__safelock_t* lk
) {
    size_t len = h->len;
    if (len == 0) {
        return false;
    }
    vela__rt__held_entry_t* items = vela__rt__held_items(h);
    if (items[len - 1].lock == lk) {
        bool was_write = items[len - 1].write;
        h->len = len - 1;
        return was_write;
    }
    for (size_t i = len - 1; i > 0; i--) {
        if (items[i - 1].lock == lk) {
            bool was_write = items[i - 1].write;
            items[i - 1] = items[len - 1];
            h->len = len - 1;
            return was_write;
        }
    }
    return false;
}

static inline void vela__rt__thread_remove_lock(vela__rt__safelock_t* lk) {
    (void)vela__rt__thread_remove_lock_in(vela__rt__held_locks(), lk);
}

#if VELA_RT_HAVE_FUTEX_RWLOCK

static inline void vela__rt__safelock_spin_pause(void) {
#if defined(__x86_64__) || defined(__i386__)
    __asm__ volatile("pause" ::: "memory");
#elif defined(__aarch64__) || defined(__arm__)
    __asm__ volatile("yield" ::: "memory");
#else
    (void)sched_yield();
#endif
}

static inline void vela__rt__safelock_init(vela__rt__safelock_t* lock) {
    atomic_init(&lock->state, 0u);
    atomic_init(&lock->writer_notify, 0u);
}

static inline void vela__rt__safelock_destroy(vela__rt__safelock_t* lock) {
    (void)lock;
}

static inline void vela__rt__safelock_close(int64_t handle) {
    vela__rt__safelock_destroy((vela__rt__safelock_t*)(uintptr_t)handle);
}

static inline bool vela__rt__safelock_is_poisoned(vela__rt__safelock_t* lock) {
    return (atomic_load_explicit(&lock->state, memory_order_acquire) & VELA__RT__RW_POISONED) != 0u;
}

static inline void vela__rt__safelock_wake_waiters(vela__rt__safelock_t* lk) {
    uint32_t s = atomic_load_explicit(&lk->state, memory_order_relaxed);
    for (;;) {
        uint32_t wait_bits = s & (VELA__RT__RW_WRITERS_WAITING | VELA__RT__RW_READERS_WAITING);
        if (wait_bits == 0u || (s & VELA__RT__RW_READ_MASK) != 0u) {
            return;
        }
        if (atomic_compare_exchange_weak_explicit(
                &lk->state, &s, s & ~wait_bits,
                memory_order_acq_rel, memory_order_relaxed)) {
            atomic_thread_fence(memory_order_seq_cst);
            if ((wait_bits & VELA__RT__RW_WRITERS_WAITING) != 0u) {
                atomic_fetch_add_explicit(&lk->writer_notify, 1u, memory_order_release);
                (void)syscall(
                    SYS_futex, (uint32_t*)&lk->writer_notify,
                    FUTEX_WAKE_PRIVATE, 0x7fffffff, NULL, NULL, 0
                );
            }
            if ((wait_bits & VELA__RT__RW_READERS_WAITING) != 0u) {
                (void)syscall(
                    SYS_futex, (uint32_t*)&lk->state,
                    FUTEX_WAKE_PRIVATE, 0x7fffffff, NULL, NULL, 0
                );
            }
            return;
        }
    }
}

/* Clears stranded wait bits when a writer exits via timeout/cancel while readers hold
   or the lock is free, waking any remaining writers and unblocked readers. */
static inline void vela__rt__safelock_clear_writer_wait(vela__rt__safelock_t* lk) {
    uint32_t s = atomic_load_explicit(&lk->state, memory_order_relaxed);
    for (;;) {
        uint32_t wait_bits = s & (VELA__RT__RW_WRITERS_WAITING | VELA__RT__RW_READERS_WAITING);
        if (wait_bits == 0u || (s & VELA__RT__RW_READ_MASK) >= VELA__RT__RW_WRITE_LOCKED) {
            return;
        }
        if (atomic_compare_exchange_weak_explicit(
                &lk->state, &s, s & ~wait_bits,
                memory_order_acq_rel, memory_order_relaxed)) {
            atomic_thread_fence(memory_order_seq_cst);
            if ((wait_bits & VELA__RT__RW_WRITERS_WAITING) != 0u) {
                atomic_fetch_add_explicit(&lk->writer_notify, 1u, memory_order_release);
                (void)syscall(
                    SYS_futex, (uint32_t*)&lk->writer_notify,
                    FUTEX_WAKE_PRIVATE, 0x7fffffff, NULL, NULL, 0
                );
            }
            if ((wait_bits & VELA__RT__RW_READERS_WAITING) != 0u) {
                (void)syscall(
                    SYS_futex, (uint32_t*)&lk->state,
                    FUTEX_WAKE_PRIVATE, 0x7fffffff, NULL, NULL, 0
                );
            }
            return;
        }
    }
}

static inline vela__rt__lock_err_t vela__rt__safelock_futex_wait(
    _Atomic uint32_t* word,
    uint32_t expected,
    bool has_timeout,
    const struct timespec* deadline,
    bool check_cancel
) {
    if (!has_timeout && !check_cancel) {
        (void)syscall(
            SYS_futex, (uint32_t*)word, FUTEX_WAIT_PRIVATE, (int)expected, NULL, NULL, 0
        );
        return VELA__RT__LOCK_OK;
    }
    struct timespec step;
    const struct timespec* wait_until = deadline;
    if (check_cancel) {
        struct timespec now;
        clock_gettime(CLOCK_MONOTONIC, &now);
        if (has_timeout && (now.tv_sec > deadline->tv_sec
            || (now.tv_sec == deadline->tv_sec && now.tv_nsec >= deadline->tv_nsec))) {
            return VELA__RT__LOCK_TIMED_OUT;
        }
        step = now;
        step.tv_nsec += 10000000L;
        if (step.tv_nsec >= 1000000000L) {
            step.tv_sec += 1;
            step.tv_nsec -= 1000000000L;
        }
        if (has_timeout && (step.tv_sec > deadline->tv_sec
            || (step.tv_sec == deadline->tv_sec && step.tv_nsec > deadline->tv_nsec))) {
            step = *deadline;
        }
        wait_until = &step;
    }
    long rc = syscall(
        SYS_futex, (uint32_t*)word, FUTEX_WAIT_BITSET_PRIVATE, (int)expected,
        wait_until, NULL, (uint32_t)FUTEX_BITSET_MATCH_ANY
    );
    if (rc == -1 && errno == ETIMEDOUT) {
        if (!check_cancel) {
            return VELA__RT__LOCK_TIMED_OUT;
        }
    }
    if (has_timeout) {
        struct timespec now;
        clock_gettime(CLOCK_MONOTONIC, &now);
        if (now.tv_sec > deadline->tv_sec
            || (now.tv_sec == deadline->tv_sec && now.tv_nsec >= deadline->tv_nsec)) {
            return VELA__RT__LOCK_TIMED_OUT;
        }
    }
    return VELA__RT__LOCK_OK;
}

static inline vela__rt__lock_err_t vela__rt__safelock_rdlock_slow(
    vela__rt__safelock_t* lk,
    bool reentrant_read,
    bool has_timeout,
    const struct timespec* deadline,
    bool check_cancel
) {
    uint32_t spins = 0;
    uint32_t s = atomic_load_explicit(&lk->state, memory_order_relaxed);
    for (;;) {
        if ((s & VELA__RT__RW_POISONED) != 0u) {
            return VELA__RT__LOCK_POISONED;
        }
        if (check_cancel && vela__rt__commit_is_cancelled()) {
            return VELA__RT__LOCK_CANCELLED;
        }
        bool can_read = (s & VELA__RT__RW_READ_MASK) < VELA__RT__RW_MAX_READERS
            && (reentrant_read || (s & VELA__RT__RW_WRITERS_WAITING) == 0u);
        if (can_read) {
            if (atomic_compare_exchange_weak_explicit(
                    &lk->state, &s, s + 1u,
                    memory_order_acquire, memory_order_relaxed)) {
                return VELA__RT__LOCK_OK;
            }
            continue;
        }
        if (spins < 16u) {
            spins++;
            vela__rt__safelock_spin_pause();
            s = atomic_load_explicit(&lk->state, memory_order_relaxed);
            continue;
        }
        if ((s & VELA__RT__RW_READERS_WAITING) == 0u) {
            if (!atomic_compare_exchange_weak_explicit(
                    &lk->state, &s, s | VELA__RT__RW_READERS_WAITING,
                    memory_order_relaxed, memory_order_relaxed)) {
                continue;
            }
            s |= VELA__RT__RW_READERS_WAITING;
        }
        vela__rt__lock_err_t wait_err = vela__rt__safelock_futex_wait(
            &lk->state, s, has_timeout, deadline, check_cancel
        );
        if (wait_err != VELA__RT__LOCK_OK) {
            return wait_err;
        }
        s = atomic_load_explicit(&lk->state, memory_order_relaxed);
    }
}

static inline vela__rt__lock_err_t vela__rt__safelock_wrlock_slow(
    vela__rt__safelock_t* lk,
    bool has_timeout,
    const struct timespec* deadline,
    bool check_cancel
) {
    uint32_t spins = 0;
    uint32_t s = atomic_load_explicit(&lk->state, memory_order_relaxed);
    for (;;) {
        if ((s & VELA__RT__RW_POISONED) != 0u) {
            return VELA__RT__LOCK_POISONED;
        }
        if (check_cancel && vela__rt__commit_is_cancelled()) {
            vela__rt__safelock_clear_writer_wait(lk);
            return VELA__RT__LOCK_CANCELLED;
        }
        if ((s & VELA__RT__RW_READ_MASK) == 0u) {
            if (atomic_compare_exchange_weak_explicit(
                    &lk->state, &s, s | VELA__RT__RW_WRITE_LOCKED,
                    memory_order_acquire, memory_order_relaxed)) {
                return VELA__RT__LOCK_OK;
            }
            continue;
        }
        if (spins < 16u) {
            spins++;
            vela__rt__safelock_spin_pause();
            s = atomic_load_explicit(&lk->state, memory_order_relaxed);
            continue;
        }
        if ((s & VELA__RT__RW_WRITERS_WAITING) == 0u) {
            if (!atomic_compare_exchange_weak_explicit(
                    &lk->state, &s, s | VELA__RT__RW_WRITERS_WAITING,
                    memory_order_relaxed, memory_order_relaxed)) {
                continue;
            }
            s |= VELA__RT__RW_WRITERS_WAITING;
        }
        uint32_t wn = atomic_load_explicit(&lk->writer_notify, memory_order_relaxed);
        atomic_thread_fence(memory_order_seq_cst);
        uint32_t s2 = atomic_load_explicit(&lk->state, memory_order_relaxed);
        if ((s2 & VELA__RT__RW_POISONED) != 0u) {
            return VELA__RT__LOCK_POISONED;
        }
        if ((s2 & VELA__RT__RW_READ_MASK) == 0u || (s2 & VELA__RT__RW_WRITERS_WAITING) == 0u) {
            s = s2;
            continue;
        }
        vela__rt__lock_err_t wait_err = vela__rt__safelock_futex_wait(
            &lk->writer_notify, wn, has_timeout, deadline, check_cancel
        );
        if (wait_err != VELA__RT__LOCK_OK) {
            vela__rt__safelock_clear_writer_wait(lk);
            return wait_err;
        }
        s = atomic_load_explicit(&lk->state, memory_order_relaxed);
    }
}

static inline vela__rt__lock_err_t vela__rt__safelock_try_rdlock(
    vela__rt__safelock_t* lk,
    bool reentrant_read
) {
    uint32_t s = atomic_load_explicit(&lk->state, memory_order_relaxed);
    for (;;) {
        if ((s & VELA__RT__RW_POISONED) != 0u) {
            return VELA__RT__LOCK_POISONED;
        }
        bool can_read = (s & VELA__RT__RW_READ_MASK) < VELA__RT__RW_MAX_READERS
            && (reentrant_read || (s & VELA__RT__RW_WRITERS_WAITING) == 0u);
        if (!can_read) {
            return VELA__RT__LOCK_TIMED_OUT;
        }
        if (atomic_compare_exchange_weak_explicit(
                &lk->state, &s, s + 1u,
                memory_order_acquire, memory_order_relaxed)) {
            return VELA__RT__LOCK_OK;
        }
    }
}

static inline vela__rt__lock_err_t vela__rt__safelock_try_wrlock(vela__rt__safelock_t* lk) {
    uint32_t s = atomic_load_explicit(&lk->state, memory_order_relaxed);
    for (;;) {
        if ((s & VELA__RT__RW_POISONED) != 0u) {
            return VELA__RT__LOCK_POISONED;
        }
        if ((s & VELA__RT__RW_READ_MASK) != 0u) {
            return VELA__RT__LOCK_TIMED_OUT;
        }
        if (atomic_compare_exchange_weak_explicit(
                &lk->state, &s, s | VELA__RT__RW_WRITE_LOCKED,
                memory_order_acquire, memory_order_relaxed)) {
            return VELA__RT__LOCK_OK;
        }
    }
}

static inline vela__rt__lock_err_t vela__rt__safelock_rdlock_unbounded(
    vela__rt__safelock_t* lk,
    bool reentrant_read
) {
    uint32_t s = atomic_load_explicit(&lk->state, memory_order_relaxed);
    uint32_t block_bits = reentrant_read
        ? VELA__RT__RW_POISONED
        : (VELA__RT__RW_WRITERS_WAITING | VELA__RT__RW_POISONED);
    if ((s & block_bits) == 0u && (s & VELA__RT__RW_READ_MASK) < VELA__RT__RW_MAX_READERS) {
        if (atomic_compare_exchange_weak_explicit(
                &lk->state, &s, s + 1u,
                memory_order_acquire, memory_order_relaxed)) {
            return VELA__RT__LOCK_OK;
        }
    }
    return vela__rt__safelock_rdlock_slow(lk, reentrant_read, false, NULL, false);
}

static inline vela__rt__lock_err_t vela__rt__safelock_wrlock_unbounded(vela__rt__safelock_t* lk) {
    uint32_t expected = 0u;
    if (atomic_compare_exchange_strong_explicit(
            &lk->state, &expected, VELA__RT__RW_WRITE_LOCKED,
            memory_order_acquire, memory_order_relaxed)) {
        return VELA__RT__LOCK_OK;
    }
    return vela__rt__safelock_wrlock_slow(lk, false, NULL, false);
}

static inline void vela__rt__safelock_unlock_read(vela__rt__safelock_t* lk) {
    uint32_t prev = atomic_fetch_sub_explicit(&lk->state, 1u, memory_order_release);
    if ((prev & VELA__RT__RW_READ_MASK) == 1u
        && (prev & (VELA__RT__RW_WRITERS_WAITING | VELA__RT__RW_READERS_WAITING)) != 0u) {
        vela__rt__safelock_wake_waiters(lk);
    }
}

static inline void vela__rt__safelock_unlock_write(vela__rt__safelock_t* lk) {
    uint32_t prev = VELA__RT__RW_WRITE_LOCKED;
    if (atomic_compare_exchange_strong_explicit(
            &lk->state, &prev, 0u,
            memory_order_release, memory_order_relaxed)) {
        return;
    }
    for (;;) {
        uint32_t wait_bits = prev & (VELA__RT__RW_WRITERS_WAITING | VELA__RT__RW_READERS_WAITING);
        uint32_t next = prev & ~(VELA__RT__RW_WRITE_LOCKED | wait_bits);
        if (atomic_compare_exchange_weak_explicit(
                &lk->state, &prev, next,
                memory_order_release, memory_order_relaxed)) {
            if (wait_bits != 0u) {
                atomic_thread_fence(memory_order_seq_cst);
                if ((wait_bits & VELA__RT__RW_WRITERS_WAITING) != 0u) {
                    atomic_fetch_add_explicit(&lk->writer_notify, 1u, memory_order_release);
                    (void)syscall(
                        SYS_futex, (uint32_t*)&lk->writer_notify,
                        FUTEX_WAKE_PRIVATE, 0x7fffffff, NULL, NULL, 0
                    );
                }
                if ((wait_bits & VELA__RT__RW_READERS_WAITING) != 0u) {
                    (void)syscall(
                        SYS_futex, (uint32_t*)&lk->state,
                        FUTEX_WAKE_PRIVATE, 0x7fffffff, NULL, NULL, 0
                    );
                }
            }
            return;
        }
    }
}

static inline void vela__rt__safelock_unlock(vela__rt__safelock_t* lk, bool write) {
    if (write) {
        vela__rt__safelock_unlock_write(lk);
    } else {
        vela__rt__safelock_unlock_read(lk);
    }
}

#else

static inline void vela__rt__safelock_init(vela__rt__safelock_t* lock) {
    if (VELA__RT__UNLIKELY(pthread_rwlock_init(&lock->rw, NULL) != 0)) {
        vela__rt__fatal_msg("vela: failed to initialize safelock\n");
    }
    atomic_init(&lock->poisoned, false);
}

static inline void vela__rt__safelock_destroy(vela__rt__safelock_t* lock) {
    if (lock != NULL) {
        (void)pthread_rwlock_destroy(&lock->rw);
    }
}

static inline void vela__rt__safelock_close(int64_t handle) {
    vela__rt__safelock_destroy((vela__rt__safelock_t*)(uintptr_t)handle);
}

static inline bool vela__rt__safelock_is_poisoned(vela__rt__safelock_t* lock) {
    return atomic_load_explicit(&lock->poisoned, memory_order_acquire);
}

static inline int vela__rt__rwlock_timedlock(
    pthread_rwlock_t* rw,
    bool write,
    const struct timespec* deadline
) {
#if defined(__APPLE__)
    for (;;) {
        int rc = write ? pthread_rwlock_trywrlock(rw) : pthread_rwlock_tryrdlock(rw);
        if (rc != EBUSY) {
            return rc;
        }
        struct timespec now;
        clock_gettime(CLOCK_REALTIME, &now);
        if (now.tv_sec > deadline->tv_sec
            || (now.tv_sec == deadline->tv_sec && now.tv_nsec >= deadline->tv_nsec)) {
            return ETIMEDOUT;
        }
        long rem_sec = (long)(deadline->tv_sec - now.tv_sec);
        long rem_nsec = deadline->tv_nsec - now.tv_nsec;
        if (rem_nsec < 0) {
            rem_sec -= 1;
            rem_nsec += 1000000000L;
        }
        struct timespec pause = { 0, 200000L };
        if (rem_sec == 0 && rem_nsec < pause.tv_nsec) {
            pause.tv_nsec = rem_nsec;
        }
        (void)nanosleep(&pause, NULL);
    }
#else
    return write
        ? pthread_rwlock_timedwrlock(rw, deadline)
        : pthread_rwlock_timedrdlock(rw, deadline);
#endif
}

static inline vela__rt__lock_err_t vela__rt__safelock_rdlock_unbounded(
    vela__rt__safelock_t* lk,
    bool reentrant_read
) {
    if (atomic_load_explicit(&lk->poisoned, memory_order_acquire)) {
        return VELA__RT__LOCK_POISONED;
    }
    /* On writer-preferring pthread_rwlock (e.g. macOS), re-locking an already-held
       read lock can deadlock behind a waiting writer; callers track nested depth via held_locks. */
    if (reentrant_read) {
        return VELA__RT__LOCK_OK;
    }
    return pthread_rwlock_rdlock(&lk->rw) == 0 ? VELA__RT__LOCK_OK : VELA__RT__LOCK_POISONED;
}

static inline vela__rt__lock_err_t vela__rt__safelock_wrlock_unbounded(vela__rt__safelock_t* lk) {
    if (atomic_load_explicit(&lk->poisoned, memory_order_acquire)) {
        return VELA__RT__LOCK_POISONED;
    }
    return pthread_rwlock_wrlock(&lk->rw) == 0 ? VELA__RT__LOCK_OK : VELA__RT__LOCK_POISONED;
}

static inline void vela__rt__safelock_unlock_read(vela__rt__safelock_t* lk) {
    (void)pthread_rwlock_unlock(&lk->rw);
}

static inline void vela__rt__safelock_unlock_write(vela__rt__safelock_t* lk) {
    (void)pthread_rwlock_unlock(&lk->rw);
}

static inline void vela__rt__safelock_unlock(vela__rt__safelock_t* lk, bool write) {
    (void)write;
    (void)pthread_rwlock_unlock(&lk->rw);
}

#endif

static inline void vela__rt__safeblock_leave_in(
    vela__rt__held_locks_t* h,
    vela__rt__safelock_t* lk,
    bool was_write
) {
#if !VELA_RT_HAVE_FUTEX_RWLOCK
    bool hw = false;
    bool hr = false;
    if (!was_write && h->len > 0 && vela__rt__thread_lock_state_in(h, lk, &hw, &hr)) {
        return;
    }
#else
    (void)h;
#endif
    vela__rt__safelock_unlock(lk, was_write);
}

static inline void vela__rt__safeblock_leave(const vela__rt__safelock_req_t* reqs, size_t count) {
    vela__rt__held_locks_t* h = vela__rt__held_locks();
    for (size_t i = count; i > 0; i--) {
        if (!reqs[i - 1].acquired || reqs[i - 1].lock == NULL) {
            continue;
        }
        vela__rt__safelock_t* lk = reqs[i - 1].lock;
        bool was_write = vela__rt__thread_remove_lock_in(h, lk);
        vela__rt__safeblock_leave_in(h, lk, was_write);
    }
}

/* Specialized non-fallible, non-region single-lock fast path (S1 + S3). */
static inline vela__rt__lock_err_t vela__rt__safeblock_enter_1(
    vela__rt__safelock_t* lk,
    bool write
) {
    vela__rt__held_locks_t* h = vela__rt__held_locks();
    bool reentrant_read = false;
    if (h->len > 0) {
        bool held_write = false;
        bool held_region = false;
        if (vela__rt__thread_lock_state_in(h, lk, &held_write, &held_region)) {
            if (held_write || write) {
                return VELA__RT__LOCK_POISONED;
            }
            reentrant_read = true;
        }
    }
    vela__rt__lock_err_t err = write
        ? vela__rt__safelock_wrlock_unbounded(lk)
        : vela__rt__safelock_rdlock_unbounded(lk, reentrant_read);
    if (err != VELA__RT__LOCK_OK) {
        return err;
    }
    vela__rt__thread_push_lock_in(h, lk, write, false);
    return VELA__RT__LOCK_OK;
}

static inline void vela__rt__safeblock_leave_1(vela__rt__safelock_t* lk, bool write) {
    vela__rt__held_locks_t* h = vela__rt__held_locks();
    (void)vela__rt__thread_remove_lock_in(h, lk);
    vela__rt__safeblock_leave_in(h, lk, write);
}

/* Specialized non-fallible, non-region dual-lock fast path (S1 + S3).
   Orders two addresses once and deduplicates identical locks with read->write promotion. */
static inline vela__rt__lock_err_t vela__rt__safeblock_enter_2(
    vela__rt__safelock_t* lk_a,
    bool write_a,
    vela__rt__safelock_t* lk_b,
    bool write_b,
    vela__rt__safelock_t** out_1,
    vela__rt__safelock_t** out_2
) {
    vela__rt__safelock_t* first;
    vela__rt__safelock_t* second;
    bool w1;
    bool w2;
    if (lk_a == lk_b) {
        first = lk_a;
        w1 = write_a || write_b;
        second = NULL;
        w2 = false;
    } else if ((uintptr_t)lk_a < (uintptr_t)lk_b) {
        first = lk_a;
        w1 = write_a;
        second = lk_b;
        w2 = write_b;
    } else {
        first = lk_b;
        w1 = write_b;
        second = lk_a;
        w2 = write_a;
    }
    vela__rt__held_locks_t* h = vela__rt__held_locks();
    bool reentrant_1 = false;
    bool reentrant_2 = false;
    if (h->len > 0) {
        bool hw = false;
        bool hr = false;
        if (vela__rt__thread_lock_state_in(h, first, &hw, &hr)) {
            if (hw || w1) {
                return VELA__RT__LOCK_POISONED;
            }
            reentrant_1 = true;
        }
        if (second != NULL && vela__rt__thread_lock_state_in(h, second, &hw, &hr)) {
            if (hw || w2) {
                return VELA__RT__LOCK_POISONED;
            }
            reentrant_2 = true;
        }
    }
    vela__rt__lock_err_t err = w1
        ? vela__rt__safelock_wrlock_unbounded(first)
        : vela__rt__safelock_rdlock_unbounded(first, reentrant_1);
    if (err != VELA__RT__LOCK_OK) {
        return err;
    }
    vela__rt__thread_push_lock_in(h, first, w1, false);
    if (second != NULL) {
        err = w2
            ? vela__rt__safelock_wrlock_unbounded(second)
            : vela__rt__safelock_rdlock_unbounded(second, reentrant_2);
        if (err != VELA__RT__LOCK_OK) {
            (void)vela__rt__thread_remove_lock_in(h, first);
            vela__rt__safeblock_leave_in(h, first, w1);
            return err;
        }
        vela__rt__thread_push_lock_in(h, second, w2, false);
    }
    *out_1 = first;
    *out_2 = second;
    return VELA__RT__LOCK_OK;
}

static inline void vela__rt__safeblock_leave_2(
    vela__rt__safelock_t* lk1,
    vela__rt__safelock_t* lk2
) {
    vela__rt__held_locks_t* h = vela__rt__held_locks();
    if (lk2 != NULL) {
        bool w2 = vela__rt__thread_remove_lock_in(h, lk2);
        vela__rt__safeblock_leave_in(h, lk2, w2);
    }
    bool w1 = vela__rt__thread_remove_lock_in(h, lk1);
    vela__rt__safeblock_leave_in(h, lk1, w1);
}

static inline vela__rt__lock_err_t vela__rt__safeblock_enter(
    vela__rt__safelock_req_t* reqs,
    size_t count,
    bool has_timeout,
    int64_t timeout_ms,
    bool check_cancel
) {
    if (count == 0) {
        return VELA__RT__LOCK_OK;
    }
    for (size_t i = 0; i < count; i++) {
        reqs[i].acquired = false;
    }
    /* In-place insertion sort by ascending lock address prevents AB-BA deadlock. */
    for (size_t i = 1; i < count; i++) {
        vela__rt__safelock_req_t key = reqs[i];
        uintptr_t key_addr = (uintptr_t)key.lock;
        size_t j = i;
        while (j > 0 && (uintptr_t)reqs[j - 1].lock > key_addr) {
            reqs[j] = reqs[j - 1];
            j--;
        }
        reqs[j] = key;
    }
    /* Deduplicate identical lock pointers, promoting read to write when either requests write. */
    size_t unique = 0;
    for (size_t i = 0; i < count; i++) {
        if (reqs[i].lock == NULL) {
            continue;
        }
        if (unique > 0 && reqs[unique - 1].lock == reqs[i].lock) {
            if (reqs[i].write) {
                reqs[unique - 1].write = true;
            }
            if (reqs[i].is_region) {
                reqs[unique - 1].is_region = true;
            }
        } else {
            reqs[unique++] = reqs[i];
        }
    }
    for (size_t i = unique; i < count; i++) {
        reqs[i].lock = NULL;
        reqs[i].write = false;
        reqs[i].acquired = false;
        reqs[i].is_region = false;
    }

    int64_t clamped_ms = timeout_ms;
    if (clamped_ms > INT64_C(31536000000)) {
        clamped_ms = INT64_C(31536000000);
    }

    struct timespec deadline;
    if (has_timeout && clamped_ms > 0) {
#if VELA_RT_HAVE_FUTEX_RWLOCK
        clock_gettime(CLOCK_MONOTONIC, &deadline);
#else
        clock_gettime(CLOCK_REALTIME, &deadline);
#endif
        int64_t add_sec = clamped_ms / 1000;
        int64_t add_nsec = (clamped_ms % 1000) * INT64_C(1000000);
        deadline.tv_sec += (time_t)add_sec;
        deadline.tv_nsec += (long)add_nsec;
        if (deadline.tv_nsec >= 1000000000L) {
            deadline.tv_sec += 1;
            deadline.tv_nsec -= 1000000000L;
        }
    }

    vela__rt__held_locks_t* h = vela__rt__held_locks();
    for (size_t i = 0; i < unique; i++) {
        vela__rt__safelock_t* lk = reqs[i].lock;
        if (check_cancel && vela__rt__commit_is_cancelled()) {
            vela__rt__safeblock_leave(reqs, i);
            return VELA__RT__LOCK_CANCELLED;
        }
        if (vela__rt__safelock_is_poisoned(lk)) {
            vela__rt__safeblock_leave(reqs, i);
            return VELA__RT__LOCK_POISONED;
        }
        bool held_write = false;
        bool held_region = false;
        bool reentrant_read = false;
        if (h->len > 0 && vela__rt__thread_lock_state_in(h, lk, &held_write, &held_region)) {
            if (reqs[i].is_region && held_region) {
                continue;
            }
            if (held_write || reqs[i].write) {
                vela__rt__safeblock_leave(reqs, i);
                return VELA__RT__LOCK_POISONED;
            }
            reentrant_read = true;
        }
#if VELA_RT_HAVE_FUTEX_RWLOCK
        vela__rt__lock_err_t lock_err;
        if (has_timeout && clamped_ms <= 0) {
            lock_err = reqs[i].write
                ? vela__rt__safelock_try_wrlock(lk)
                : vela__rt__safelock_try_rdlock(lk, reentrant_read);
        } else if (!has_timeout && !check_cancel) {
            lock_err = reqs[i].write
                ? vela__rt__safelock_wrlock_unbounded(lk)
                : vela__rt__safelock_rdlock_unbounded(lk, reentrant_read);
        } else {
            lock_err = reqs[i].write
                ? vela__rt__safelock_wrlock_slow(lk, has_timeout, &deadline, check_cancel)
                : vela__rt__safelock_rdlock_slow(lk, reentrant_read, has_timeout, &deadline, check_cancel);
        }
        if (lock_err != VELA__RT__LOCK_OK) {
            vela__rt__safeblock_leave(reqs, i);
            return lock_err;
        }
#else
        int rc;
        if (reentrant_read) {
            rc = 0;
        } else if (has_timeout && clamped_ms <= 0) {
            rc = reqs[i].write ? pthread_rwlock_trywrlock(&lk->rw) : pthread_rwlock_tryrdlock(&lk->rw);
        } else if (check_cancel) {
            for (;;) {
                if (vela__rt__commit_is_cancelled()) {
                    vela__rt__safeblock_leave(reqs, i);
                    return VELA__RT__LOCK_CANCELLED;
                }
                if (atomic_load_explicit(&lk->poisoned, memory_order_acquire)) {
                    vela__rt__safeblock_leave(reqs, i);
                    return VELA__RT__LOCK_POISONED;
                }
                struct timespec now;
                clock_gettime(CLOCK_REALTIME, &now);
                if (has_timeout && (now.tv_sec > deadline.tv_sec
                    || (now.tv_sec == deadline.tv_sec && now.tv_nsec >= deadline.tv_nsec))) {
                    rc = ETIMEDOUT;
                    break;
                }
                struct timespec step = now;
                step.tv_nsec += 10000000L;
                if (step.tv_nsec >= 1000000000L) {
                    step.tv_sec += 1;
                    step.tv_nsec -= 1000000000L;
                }
                if (has_timeout && (step.tv_sec > deadline.tv_sec
                    || (step.tv_sec == deadline.tv_sec && step.tv_nsec > deadline.tv_nsec))) {
                    step = deadline;
                }
                rc = vela__rt__rwlock_timedlock(&lk->rw, reqs[i].write, &step);
                if (rc != ETIMEDOUT) {
                    break;
                }
            }
        } else if (has_timeout) {
            rc = vela__rt__rwlock_timedlock(&lk->rw, reqs[i].write, &deadline);
        } else {
            rc = reqs[i].write ? pthread_rwlock_wrlock(&lk->rw) : pthread_rwlock_rdlock(&lk->rw);
        }
        if (rc != 0) {
            vela__rt__safeblock_leave(reqs, i);
            if (rc == ETIMEDOUT || rc == EBUSY) {
                return VELA__RT__LOCK_TIMED_OUT;
            }
            return VELA__RT__LOCK_POISONED;
        }
#endif
        vela__rt__thread_push_lock_in(h, lk, reqs[i].write, reqs[i].is_region);
        reqs[i].acquired = true;
    }
    return VELA__RT__LOCK_OK;
}

VELA__RT__MAYBE_UNUSED VELA__RT__COLD static _Noreturn void vela__rt__safeblock_trap(vela__rt__lock_err_t err, const char* at) {
    const char* why = "lock failed";
    if (err == VELA__RT__LOCK_TIMED_OUT) {
        why = "lock timed out";
    } else if (err == VELA__RT__LOCK_CANCELLED) {
        why = "lock wait cancelled";
    } else if (err == VELA__RT__LOCK_POISONED) {
        why = "lock poisoned or same-thread re-entrancy detected";
    }
    fflush(stdout);
    fprintf(stderr, "vela: lock failed at %s: %s\n", at, why);
    abort();
}
#else
typedef struct vela__rt__safelock vela__rt__safelock_t;
#endif

typedef struct vela__rt__region vela__rt__region;

typedef struct vela__rt__region_ref {
    vela__rt__region** slot;
    struct vela__rt__region_ref* next;
} vela__rt__region_ref;

struct vela__rt__region {
    vela__rt__chunk* newest;
    vela__rt__closer* closers;
    size_t fixed_cap;
    vela__rt__safelock_t* lock;
    pthread_mutex_t* alloc_lock;
    vela__rt__region_ref* refs;
    bool spliceable;
};

#define VELA__RT__REGION_EMPTY { NULL, NULL, 0, NULL, NULL, NULL, false }

VELA__RT__MAYBE_UNUSED VELA__RT__COLD static _Noreturn void vela__rt__out_of_memory(void) {
    fflush(stdout);
    fputs("vela: out of memory\n", stderr);
    abort();
}

#if VELA_RT_NEED_SAFEBLOCKS
static inline void vela__rt__region_enable_sync(vela__rt__region* r, vela__rt__safelock_t* lock) {
    vela__rt__safelock_init(lock);
    r->lock = lock;
    pthread_mutex_t* mu = (pthread_mutex_t*)malloc(sizeof(pthread_mutex_t));
    if (mu == NULL) {
        vela__rt__out_of_memory();
    }
    if (pthread_mutex_init(mu, NULL) != 0) {
        free(mu);
        vela__rt__out_of_memory();
    }
    r->alloc_lock = mu;
}
#endif

static inline void vela__rt__region_alloc_lock(vela__rt__region* r) {
    if (r->alloc_lock != NULL) {
        pthread_mutex_lock(r->alloc_lock);
    }
}

static inline void vela__rt__region_alloc_unlock(vela__rt__region* r) {
    if (r->alloc_lock != NULL) {
        pthread_mutex_unlock(r->alloc_lock);
    }
}

enum {
    VELA__RT__CHUNK_FIRST = 4096,
    VELA__RT__CHUNK_MAX = 1 << 20,
    VELA__RT__CHUNK_CACHE_BUCKETS = 6
};

typedef struct vela__rt__chunk_cache {
    vela__rt__chunk* heads[VELA__RT__CHUNK_CACHE_BUCKETS];
    size_t counts[VELA__RT__CHUNK_CACHE_BUCKETS];
} vela__rt__chunk_cache;

static pthread_once_t vela__rt__chunk_cache_once = PTHREAD_ONCE_INIT;
static pthread_key_t vela__rt__chunk_cache_key;

static inline unsigned vela__rt__chunk_bucket(size_t total) {
    if (total < VELA__RT__CHUNK_FIRST || (total & (total - 1)) != 0) {
        return VELA__RT__CHUNK_CACHE_BUCKETS;
    }
    unsigned b = 0;
    size_t sz = VELA__RT__CHUNK_FIRST;
    while (sz < total && b < VELA__RT__CHUNK_CACHE_BUCKETS) {
        sz *= 2;
        b++;
    }
    return b;
}

static inline size_t vela__rt__chunk_bucket_cap(unsigned b) {
    static const size_t caps[VELA__RT__CHUNK_CACHE_BUCKETS] = { 8, 4, 4, 2, 2, 1 };
    return caps[b];
}

static inline void vela__rt__chunk_cache_free_all(vela__rt__chunk_cache* cache) {
    if (cache == NULL) {
        return;
    }
    for (unsigned b = 0; b < VELA__RT__CHUNK_CACHE_BUCKETS; b++) {
        vela__rt__chunk* c = cache->heads[b];
        while (c != NULL) {
            vela__rt__chunk* prev = c->previous;
            free(c);
            c = prev;
        }
        cache->heads[b] = NULL;
        cache->counts[b] = 0;
    }
}

static _Thread_local vela__rt__chunk_cache* vela__rt__tls_chunk_cache = NULL;

static void vela__rt__chunk_cache_destroy(void* ptr) {
    vela__rt__chunk_cache* cache = (vela__rt__chunk_cache*)ptr;
    vela__rt__tls_chunk_cache = NULL;
    vela__rt__chunk_cache_free_all(cache);
    free(cache);
}

static void vela__rt__chunk_cache_key_init(void) {
    (void)pthread_key_create(&vela__rt__chunk_cache_key, vela__rt__chunk_cache_destroy);
}

static inline vela__rt__chunk_cache* vela__rt__chunk_cache_get(void) {
    vela__rt__chunk_cache* cache = vela__rt__tls_chunk_cache;
    if (cache != NULL) {
        return cache;
    }
    (void)pthread_once(&vela__rt__chunk_cache_once, vela__rt__chunk_cache_key_init);
    cache = (vela__rt__chunk_cache*)calloc(1, sizeof(vela__rt__chunk_cache));
    if (cache == NULL) {
        return NULL;
    }
    if (pthread_setspecific(vela__rt__chunk_cache_key, cache) != 0) {
        free(cache);
        return NULL;
    }
    vela__rt__tls_chunk_cache = cache;
    return cache;
}

static inline vela__rt__chunk* vela__rt__chunk_alloc(size_t header, size_t capacity) {
    if (VELA__RT__UNLIKELY(capacity > SIZE_MAX - header)) {
        vela__rt__out_of_memory();
    }
    size_t total = header + capacity;
    unsigned b = vela__rt__chunk_bucket(total);
    if (b < VELA__RT__CHUNK_CACHE_BUCKETS) {
        vela__rt__chunk_cache* cache = vela__rt__tls_chunk_cache;
        if (cache != NULL && cache->heads[b] != NULL) {
            vela__rt__chunk* chunk = cache->heads[b];
            cache->heads[b] = chunk->previous;
            cache->counts[b]--;
            chunk->size = capacity;
            return chunk;
        }
    }
    vela__rt__chunk* chunk = malloc(total);
    if (VELA__RT__UNLIKELY(chunk == NULL)) {
        vela__rt__out_of_memory();
    }
    chunk->size = capacity;
    return chunk;
}

static inline void vela__rt__chunk_free(vela__rt__chunk* chunk) {
    size_t total = sizeof(vela__rt__chunk) + chunk->size;
    unsigned b = vela__rt__chunk_bucket(total);
    if (b < VELA__RT__CHUNK_CACHE_BUCKETS) {
        vela__rt__chunk_cache* cache = vela__rt__chunk_cache_get();
        if (cache != NULL && cache->counts[b] < vela__rt__chunk_bucket_cap(b)) {
            chunk->previous = cache->heads[b];
            cache->heads[b] = chunk;
            cache->counts[b]++;
            return;
        }
    }
    free(chunk);
}

VELA__RT__MAYBE_UNUSED VELA__RT__COLD static _Noreturn void vela__rt__global_region_overflow(size_t fixed_cap) {
    fflush(stdout);
    fprintf(stderr, "vela: global region exceeded %zu bytes\n", fixed_cap);
    abort();
}

/* Double ordinary chunks up to 1 MB; oversized allocs go behind newest so small bumps keep the tip. */
static inline void* vela__rt__region_grow_unlocked(vela__rt__region* r, size_t size) {
    if (VELA__RT__UNLIKELY(r->fixed_cap > 0)) {
        vela__rt__global_region_overflow(r->fixed_cap);
    }
    size_t header = sizeof(vela__rt__chunk);
    size_t total = VELA__RT__CHUNK_FIRST;
    if (r->newest != NULL) {
        size_t previous = r->newest->size + header;
        bool ordinary = previous <= VELA__RT__CHUNK_MAX && (previous & (previous - 1)) == 0;
        if (ordinary) {
            total = previous >= VELA__RT__CHUNK_MAX / 2 ? VELA__RT__CHUNK_MAX : previous * 2;
        }
    }
    size_t capacity = total - header;
    bool own = r->newest != NULL ? size > capacity / 2 : size > capacity;
    if (own) {
        capacity = size;
    }
    vela__rt__chunk* chunk = vela__rt__chunk_alloc(header, capacity);
    chunk->used = size;
    if (own && r->newest != NULL) {
        chunk->previous = r->newest->previous;
        r->newest->previous = chunk;
    } else {
        chunk->previous = r->newest;
        r->newest = chunk;
    }
    return chunk->data;
}

/* Ensures allocation sits at newest->data's tip so repeated joins grow in place. */
static inline void* vela__rt__region_grow_newest_unlocked(vela__rt__region* r, size_t size, size_t capacity) {
    if (VELA__RT__UNLIKELY(r->fixed_cap > 0)) {
        vela__rt__global_region_overflow(r->fixed_cap);
    }
    size_t header = sizeof(vela__rt__chunk);
    if (capacity < size) {
        capacity = size;
    }
    vela__rt__chunk* chunk = vela__rt__chunk_alloc(header, capacity);
    chunk->used = size;
    chunk->previous = r->newest;
    r->newest = chunk;
    return chunk->data;
}

static inline void* vela__rt__region_grow(vela__rt__region* r, size_t size) {
    vela__rt__region_alloc_lock(r);
    void* p = vela__rt__region_grow_unlocked(r, size);
    vela__rt__region_alloc_unlock(r);
    return p;
}

static inline void* vela__rt__region_grow_newest(vela__rt__region* r, size_t size, size_t capacity) {
    vela__rt__region_alloc_lock(r);
    void* p = vela__rt__region_grow_newest_unlocked(r, size, capacity);
    vela__rt__region_alloc_unlock(r);
    return p;
}

static inline void* vela__rt__region_alloc_unlocked(vela__rt__region* r, size_t size, size_t align) {
    vela__rt__chunk* chunk = r->newest;
    if (chunk != NULL) {
        size_t start = (chunk->used + (align - 1)) & ~(align - 1);
        if (start <= chunk->size && size <= chunk->size - start) {
            chunk->used = start + size;
            return chunk->data + start;
        }
    }
    return vela__rt__region_grow_unlocked(r, size);
}

static inline void* vela__rt__region_alloc(vela__rt__region* r, size_t size, size_t align) {
    vela__rt__region_alloc_lock(r);
    void* p = vela__rt__region_alloc_unlocked(r, size, align);
    vela__rt__region_alloc_unlock(r);
    return p;
}

static inline void vela__rt__region_add_closer(vela__rt__region* r, int64_t handle, void (*close_fn)(int64_t)) {
    vela__rt__region_alloc_lock(r);
    vela__rt__closer* closer = vela__rt__region_alloc_unlocked(r, sizeof(vela__rt__closer), _Alignof(vela__rt__closer));
    closer->next = r->closers;
    closer->handle = handle;
    closer->close_fn = close_fn;
    r->closers = closer;
    vela__rt__region_alloc_unlock(r);
}

/* Tracks a live &m->region pointer inside a spliceable worker region so region_splice
   rewrites it to the destination region before the worker channel is destroyed. */
static inline void vela__rt__region_track_ref(vela__rt__region* r, vela__rt__region** slot) {
    vela__rt__region_alloc_lock(r);
    vela__rt__region_ref* ref = vela__rt__region_alloc_unlocked(r, sizeof(vela__rt__region_ref), _Alignof(vela__rt__region_ref));
    ref->slot = slot;
    ref->next = r->refs;
    r->refs = ref;
    vela__rt__region_alloc_unlock(r);
}

#if VELA_RT_NEED_SAFEBLOCKS
static inline void vela__rt__safelock_init_in(vela__rt__region* r, vela__rt__safelock_t* lock) {
    vela__rt__safelock_init(lock);
    vela__rt__region_add_closer(r, (int64_t)(uintptr_t)lock, vela__rt__safelock_close);
}
#endif

static inline void* vela__rt__new(vela__rt__region* r, const void* value, size_t size, size_t align) {
    void* p = vela__rt__region_alloc(r, size, align);
    memcpy(p, value, size);
    return p;
}

VELA__RT__MAYBE_UNUSED VELA__RT__COLD static _Noreturn void vela__rt__index_trap(int64_t i, int64_t len, const char* at) {
    fflush(stdout);
    fprintf(stderr, "vela: index %lld is out of range 0..%lld at %s\n", (long long)i, (long long)len, at);
    abort();
}

static inline int64_t vela__rt__index(int64_t i, int64_t len, const char* at) {
    if (VELA__RT__UNLIKELY(i < 0 || i >= len)) {
        vela__rt__index_trap(i, len, at);
    }
    return i;
}

VELA__RT__MAYBE_UNUSED VELA__RT__COLD static _Noreturn void vela__rt__part_order_trap(
    int64_t from,
    int64_t to,
    const char* what,
    const char* at
) {
    fflush(stdout);
    fprintf(stderr, "vela: %s %lld..%lld ends before it starts at %s\n", what, (long long)from, (long long)to, at);
    abort();
}

VELA__RT__MAYBE_UNUSED VELA__RT__COLD static _Noreturn void vela__rt__part_range_trap(
    int64_t from,
    int64_t to,
    int64_t len,
    const char* what,
    const char* at
) {
    fflush(stdout);
    fprintf(stderr, "vela: %s %lld..%lld is out of range 0..%lld at %s\n", what, (long long)from, (long long)to, (long long)len, at);
    abort();
}

static inline void vela__rt__part(int64_t from, int64_t to, int64_t len, const char* what, const char* at) {
    if (VELA__RT__UNLIKELY(to < from)) {
        vela__rt__part_order_trap(from, to, what, at);
    }
    if (VELA__RT__UNLIKELY(from < 0 || to > len)) {
        vela__rt__part_range_trap(from, to, len, what, at);
    }
}

VELA__RT__MAYBE_UNUSED VELA__RT__COLD static _Noreturn void vela__rt__text_cut_trap(
    int64_t from,
    int64_t to,
    int64_t bound,
    const char* at
) {
    fflush(stdout);
    fprintf(stderr, "vela: text %lld..%lld cuts through a character at byte %lld at %s\n", (long long)from, (long long)to,
            (long long)bound, at);
    abort();
}

/* Rejects slice bounds landing mid-UTF-8 continuation byte (0b10xxxxxx). */
static inline vela__rt__text vela__rt__text_part(vela__rt__text text, int64_t from, int64_t to, const char* at) {
    vela__rt__part(from, to, text.len, "text", at);
    int64_t bounds[2] = { from, to };
    for (int i = 0; i < 2; i++) {
        int64_t bound = bounds[i];
        if (VELA__RT__UNLIKELY(bound < text.len && ((unsigned char)text.bytes[bound] & 0xC0) == 0x80)) {
            vela__rt__text_cut_trap(from, to, bound, at);
        }
    }
    return (vela__rt__text){ text.bytes + from, to - from };
}

/* Per-run hash seed thwarts hash flooding without changing insertion-ordered iteration. */
static inline uint64_t vela__rt__hash_seed(void) {
    static _Atomic uint64_t seed = 0;
    uint64_t cur = atomic_load_explicit(&seed, memory_order_relaxed);
    if (cur == 0) {
        uint64_t local = 0;
        uint64_t val = ((uint64_t)time(NULL) * UINT64_C(0x9e3779b97f4a7c15)) ^ (uint64_t)(uintptr_t)&local ^ UINT64_C(0x243f6a8885a308d3);
        val |= 1;
        uint64_t expected = 0;
        if (atomic_compare_exchange_strong_explicit(
                &seed, &expected, val, memory_order_acq_rel, memory_order_relaxed)) {
            cur = val;
        } else {
            cur = expected;
        }
    }
    return cur;
}

static inline uint64_t vela__rt__mix(uint64_t x) {
    x ^= x >> 32;
    x *= UINT64_C(0xd6e8feb86659fd93);
    x ^= x >> 32;
    x *= UINT64_C(0xd6e8feb86659fd93);
    x ^= x >> 32;
    return x;
}

static inline uint64_t vela__rt__hash_bytes(uint64_t h, const char* bytes, int64_t len) {
    size_t n = len < 0 ? 0 : (size_t)len;
    size_t i = 0;
    for (; i + 8 <= n; i += 8) {
        uint64_t word;
        memcpy(&word, bytes + i, 8);
        h = (h ^ word) * UINT64_C(0x100000001b3);
        h ^= h >> 29;
    }
    uint64_t tail = 0;
    if (i < n) {
        memcpy(&tail, bytes + i, n - i);
    }
    return vela__rt__mix(h ^ tail ^ ((uint64_t)n << 56));
}

/* A hash as a map keeps it: never 0, which marks an entry taken out. */
static inline uint64_t vela__rt__kept_hash(uint64_t h) {
    return h == 0 ? 1 : h;
}

VELA__RT__MAYBE_UNUSED VELA__RT__COLD static _Noreturn void vela__rt__no_key(const char* at) {
    vela__rt__int_trap("no such key in the map", at);
}

/* Map control-byte helpers (0x00 empty, 0x01 tombstone, 0x80|h2 occupied). */
static inline uint8_t vela__rt__map_h2(uint64_t h) {
    return (uint8_t)((h >> 57) | UINT64_C(0x80));
}

static inline uint64_t vela__rt__map_load_group(const uint8_t* ctrl, uint64_t g) {
    uint64_t word;
    memcpy(&word, ctrl + g, 8);
#if defined(__BYTE_ORDER__) && __BYTE_ORDER__ == __ORDER_BIG_ENDIAN__
#if defined(__GNUC__) || defined(__clang__)
    word = __builtin_bswap64(word);
#else
    word = ((word & UINT64_C(0x00000000000000ff)) << 56) |
           ((word & UINT64_C(0x000000000000ff00)) << 40) |
           ((word & UINT64_C(0x0000000000ff0000)) << 24) |
           ((word & UINT64_C(0x00000000ff000000)) << 8)  |
           ((word & UINT64_C(0x000000ff00000000)) >> 8)  |
           ((word & UINT64_C(0x0000ff0000000000)) >> 24) |
           ((word & UINT64_C(0x00ff000000000000)) >> 40) |
           ((word & UINT64_C(0xff00000000000000)) >> 56);
#endif
#endif
    return word;
}

static inline uint64_t vela__rt__map_group_match(uint64_t word, uint8_t byte) {
    uint64_t x = word ^ (UINT64_C(0x0101010101010101) * (uint64_t)byte);
    return (x - UINT64_C(0x0101010101010101)) & ~x & UINT64_C(0x8080808080808080);
}

static inline uint64_t vela__rt__map_group_empty(uint64_t word) {
    return (word - UINT64_C(0x0101010101010101)) & ~word & UINT64_C(0x8080808080808080);
}

static inline uint64_t vela__rt__map_group_avail(uint64_t word) {
    /* Both EMPTY (0x00) and TOMBSTONE (0x01) have MSB == 0; occupied entries have MSB == 1. */
    return ~word & UINT64_C(0x8080808080808080);
}

static inline unsigned vela__rt__map_ctz64(uint64_t mask) {
#if defined(__GNUC__) || defined(__clang__)
    return (unsigned)__builtin_ctzll(mask);
#else
    unsigned n = 0;
    while ((mask & 1u) == 0u) {
        mask >>= 1;
        n++;
    }
    return n;
#endif
}

static inline void vela__rt__free_handle(int64_t handle) {
    free((void*)(uintptr_t)handle);
}

/* Shared zeroed 8-byte control group for lazy empty maps (zero heap alloc until first insert). */
VELA__RT__MAYBE_UNUSED static const uint8_t vela__rt__map_empty_ctrl[8] = { 0 };

/* Slot indices are signed 32-bit ints, capping map capacity below 2^30. */
static inline size_t vela__rt__map_align_up(size_t offset, size_t align) {
    size_t rem = offset % align;
    return rem == 0 ? offset : offset + (align - rem);
}

static inline size_t vela__rt__map_part(size_t* cursor, int64_t count, size_t size, size_t align, size_t* max_align) {
    if (VELA__RT__UNLIKELY(count > (INT64_C(1) << 31))) {
        vela__rt__fatal_msg("vela: a map can't hold more than 2^30 keys\n");
    }
    if (count <= 0) {
        return 0;
    }
    if (VELA__RT__UNLIKELY((uint64_t)count > SIZE_MAX / size)) {
        vela__rt__out_of_memory();
    }
    size_t bytes = (size_t)count * size;
    size_t off = vela__rt__map_align_up(*cursor, align);
    if (VELA__RT__UNLIKELY(off < *cursor || bytes > SIZE_MAX - off)) {
        vela__rt__out_of_memory();
    }
    if (align > *max_align) {
        *max_align = align;
    }
    *cursor = off + bytes;
    return off;
}

static inline void* vela__rt__map_block_alloc(vela__rt__region* r, size_t total, size_t max_align) {
    if (total == 0) {
        return NULL;
    }
    if (r->fixed_cap > 0) {
        return vela__rt__region_alloc(r, total, max_align);
    }
    void* room = malloc(total);
    if (VELA__RT__UNLIKELY(room == NULL)) {
        vela__rt__out_of_memory();
    }
    return room;
}

static inline void vela__rt__map_release_heap(vela__rt__region* r, void* ptr, bool defer) {
    if (ptr == NULL) {
        return;
    }
    if (defer) {
        vela__rt__region_add_closer(r, (int64_t)(uintptr_t)ptr, vela__rt__free_handle);
    } else {
        free(ptr);
    }
}

static inline void vela__rt__map_release(vela__rt__region* r, void* ptr, bool defer) {
    if (ptr == NULL || r->fixed_cap > 0) {
        return;
    }
    vela__rt__map_release_heap(r, ptr, defer);
}

static inline void vela__rt__map_alive_fill(uint64_t* alive, int64_t kept, int64_t words) {
    if (words <= 0) {
        return;
    }
    int64_t full = kept >> 6;
    if (full > 0) {
        memset(alive, 0xFF, (size_t)full * sizeof(uint64_t));
    }
    int64_t rem = kept & 63;
    int64_t tail_start = full;
    if (rem > 0 && full < words) {
        alive[full] = (UINT64_C(1) << rem) - 1;
        tail_start = full + 1;
    }
    if (tail_start < words) {
        memset(alive + tail_start, 0, (size_t)(words - tail_start) * sizeof(uint64_t));
    }
}

static inline uint8_t vela__rt__text_at(vela__rt__text t, int64_t i, const char* at) {
    return (uint8_t)t.bytes[vela__rt__index(i, t.len, at)];
}

VELA__RT__MAYBE_UNUSED VELA__RT__COLD static _Noreturn void vela__rt__negative_count_trap(int64_t len, const char* at) {
    fflush(stdout);
    fprintf(stderr, "vela: count %lld is negative at %s\n", (long long)len, at);
    abort();
}

static inline void* vela__rt__region_items(vela__rt__region* r, int64_t len, size_t size, size_t align, const char* at) {
    if (VELA__RT__UNLIKELY(len < 0)) {
        vela__rt__negative_count_trap(len, at);
    }
    if (VELA__RT__UNLIKELY((uint64_t)len > SIZE_MAX / size)) {
        vela__rt__out_of_memory();
    }
    return vela__rt__region_alloc(r, (size_t)len * size, align);
}

/* Empty slices still require a non-NULL aligned pointer. */
static inline void* vela__rt__no_items(void) {
    static _Alignas(max_align_t) char none[1];
    return none;
}

/* Copy-on-alias slice buffer: appends grow in place only when their end matches room->end. */

typedef struct vela__rt__room {
    char* end;
    char* limit;
} vela__rt__room;

VELA__RT__MAYBE_UNUSED VELA__RT__COLD static _Noreturn void vela__rt__empty_trap(const char* at) {
    fflush(stdout);
    fprintf(stderr, "vela: del() on an empty slice at %s\n", at);
    abort();
}

VELA__RT__MAYBE_UNUSED VELA__RT__COLD static _Noreturn void vela__rt__not_empty_trap(const char* what, const char* at) {
    fflush(stdout);
    fprintf(stderr, "vela: %s on an empty slice at %s\n", what, at);
    abort();
}

static inline void vela__rt__not_empty_for(int64_t len, const char* what, const char* at) {
    if (VELA__RT__UNLIKELY(len == 0)) {
        vela__rt__not_empty_trap(what, at);
    }
}

static inline void vela__rt__not_empty(int64_t len, const char* at) {
    if (VELA__RT__UNLIKELY(len == 0)) {
        vela__rt__empty_trap(at);
    }
}

static inline void vela__rt__room_extend(vela__rt__region* r, vela__rt__room* room, size_t wanted, size_t size) {
    vela__rt__region_alloc_lock(r);
    vela__rt__chunk* chunk = r->newest;
    if (chunk != NULL && room->limit == (char*)chunk->data + chunk->used) {
        size_t spare = chunk->size - chunk->used;
        size_t more = wanted < size ? size : wanted;
        if (more > spare) {
            more = spare - spare % size;
        }
        chunk->used += more;
        room->limit += more;
    }
    vela__rt__region_alloc_unlock(r);
}

static inline void* vela__rt__items_insert(vela__rt__region* r, void* items, int64_t len, vela__rt__room** room, int64_t index,
                                           size_t size, size_t align) {
    char* old = items;
    size_t n = (size_t)len;
    size_t i = (size_t)index;
    vela__rt__room* own = *room;
    if (own != NULL && old + n * size == own->end) {
        if ((size_t)(own->limit - own->end) < size) {
            vela__rt__room_extend(r, own, n * size, size);
        }
        if ((size_t)(own->limit - own->end) >= size) {
            memmove(old + (i + 1) * size, old + i * size, (n - i) * size);
            own->end += size;
            return old;
        }
    }
    size_t header = (sizeof(vela__rt__room) + align - 1) & ~(align - 1);
    if (n > (SIZE_MAX - header) / size / 2 - 4) {
        vela__rt__out_of_memory();
    }
    size_t capacity = n < 4 ? 4 : 2 * n;
    size_t block_align = align > _Alignof(vela__rt__room) ? align : _Alignof(vela__rt__room);
    char* block = vela__rt__region_alloc(r, header + capacity * size, block_align);
    char* fresh = block + header;
    memcpy(fresh, old, i * size);
    memcpy(fresh + (i + 1) * size, old + i * size, (n - i) * size);
    vela__rt__room* made = (vela__rt__room*)(void*)block;
    made->end = fresh + (n + 1) * size;
    made->limit = fresh + capacity * size;
    *room = made;
    return fresh;
}

static inline void vela__rt__items_remove(void* items, int64_t len, vela__rt__room* room, int64_t index, size_t size) {
    char* at = items;
    size_t n = (size_t)len;
    size_t i = (size_t)index;
    memmove(at + i * size, at + (i + 1) * size, (n - i - 1) * size);
    if (room != NULL && at + n * size == room->end) {
        room->end -= size;
    }
}

static inline vela__rt__text vela__rt__join(vela__rt__region* r, const vela__rt__text* parts, size_t count) {
    uint64_t len = 0;
    for (size_t i = 0; i < count; i++) {
        if ((uint64_t)parts[i].len > (uint64_t)INT64_MAX - len) {
            vela__rt__out_of_memory();
        }
        len += (uint64_t)parts[i].len;
    }
    if (len > SIZE_MAX) {
        vela__rt__out_of_memory();
    }
    /* Fast path: text already at the newest chunk tip grows in place across += chains. */
    vela__rt__region_alloc_lock(r);
    vela__rt__chunk* chunk = r->newest;
    bool at_tip = count > 0 && parts[0].len > 0 && chunk != NULL && parts[0].bytes + parts[0].len == (const char*)chunk->data + chunk->used;
    char* reserved_tail = NULL;
    if (at_tip) {
        size_t rest = (size_t)len - (size_t)parts[0].len;
        if (rest <= chunk->size - chunk->used) {
            reserved_tail = (char*)chunk->data + chunk->used;
            chunk->used += rest;
        }
    }
    vela__rt__region_alloc_unlock(r);
    if (reserved_tail != NULL) {
        char* tail = reserved_tail;
        for (size_t i = 1; i < count; i++) {
            if (parts[i].len > 0) {
                memcpy(tail, parts[i].bytes, (size_t)parts[i].len);
                tail += parts[i].len;
            }
        }
        return (vela__rt__text){ parts[0].bytes, (int64_t)len };
    }
    char* bytes = !at_tip ? vela__rt__region_alloc(r, (size_t)len, 1)
                          : vela__rt__region_grow_newest(r, (size_t)len, (size_t)len <= SIZE_MAX / 2 ? (size_t)len * 2 : (size_t)len);
    size_t at = 0;
    for (size_t i = 0; i < count; i++) {
        if (parts[i].len > 0) {
            memcpy(bytes + at, parts[i].bytes, (size_t)parts[i].len);
            at += (size_t)parts[i].len;
        }
    }
    return (vela__rt__text){ bytes, (int64_t)len };
}

static inline vela__rt__text vela__rt__text_in(vela__rt__region* r, const char* bytes, size_t len) {
    char* copy = vela__rt__region_alloc(r, len, 1);
    if (len > 0) {
        memcpy(copy, bytes, len);
    }
    return (vela__rt__text){ copy, (int64_t)len };
}

/* Fast locale-independent base-10 integer formatting (two digits per division). */
VELA__RT__MAYBE_UNUSED static size_t vela__rt__fmt_u64(char* out, uint64_t x) {
    static const char digits[201] =
        "0001020304050607080910111213141516171819"
        "2021222324252627282930313233343536373839"
        "4041424344454647484950515253545556575859"
        "6061626364656667686970717273747576777879"
        "8081828384858687888990919293949596979899";
    char tmp[20];
    size_t pos = sizeof tmp;
    while (x >= 100) {
        uint64_t q = x / 100;
        size_t r = (size_t)(x - q * 100) * 2;
        x = q;
        pos -= 2;
        tmp[pos] = digits[r];
        tmp[pos + 1] = digits[r + 1];
    }
    if (x < 10) {
        tmp[--pos] = (char)('0' + x);
    } else {
        size_t r = (size_t)x * 2;
        pos -= 2;
        tmp[pos] = digits[r];
        tmp[pos + 1] = digits[r + 1];
    }
    size_t len = sizeof tmp - pos;
    memcpy(out, tmp + pos, len);
    return len;
}

VELA__RT__MAYBE_UNUSED static size_t vela__rt__fmt_i64(char* out, int64_t x) {
    if (x < 0) {
        out[0] = '-';
        return 1 + vela__rt__fmt_u64(out + 1, (uint64_t)0 - (uint64_t)x);
    }
    return vela__rt__fmt_u64(out, (uint64_t)x);
}

static inline vela__rt__text vela__rt__int_str(vela__rt__region* r, int64_t x) {
    char digits[24];
    size_t len = vela__rt__fmt_i64(digits, x);
    return vela__rt__text_in(r, digits, len);
}

static inline vela__rt__text vela__rt__uint_str(vela__rt__region* r, uint64_t x) {
    char digits[24];
    size_t len = vela__rt__fmt_u64(digits, x);
    return vela__rt__text_in(r, digits, len);
}

static inline vela__rt__text vela__rt__char_str(vela__rt__region* r, uint8_t c) {
    char byte = (char)c;
    return vela__rt__text_in(r, &byte, 1);
}

static inline vela__rt__text vela__rt__float_str(vela__rt__region* r, double x) {
    if (isnan(x)) {
        return vela__rt__text_in(r, "nan", 3);
    }
    char digits[32];
    int len = snprintf(digits, sizeof digits, "%g", x);
    return vela__rt__text_in(r, digits, (size_t)len);
}

static inline vela__rt__text vela__rt__bool_str(vela__rt__region* r, bool x) {
    (void)r;
    return x ? VELA__RT__TEXT("true") : VELA__RT__TEXT("false");
}

static inline vela__rt__text vela__rt__text_str(vela__rt__region* r, vela__rt__text x) {
    return vela__rt__text_in(r, x.bytes, (size_t)x.len);
}

/* Stack scratch buffer for formatting numbers inside joins without region allocation. */
#define VELA__RT__NUMBER_ROOM 32

static inline vela__rt__text vela__rt__int_view(char* room, int64_t x) {
    size_t len = vela__rt__fmt_i64(room, x);
    return (vela__rt__text){ room, (int64_t)len };
}

static inline vela__rt__text vela__rt__uint_view(char* room, uint64_t x) {
    size_t len = vela__rt__fmt_u64(room, x);
    return (vela__rt__text){ room, (int64_t)len };
}

static inline vela__rt__text vela__rt__char_view(char* room, uint8_t c) {
    room[0] = (char)c;
    return (vela__rt__text){ room, 1 };
}

static inline vela__rt__text vela__rt__float_view(char* room, double x) {
    if (isnan(x)) {
        return VELA__RT__TEXT("nan");
    }
    int len = snprintf(room, VELA__RT__NUMBER_ROOM, "%g", x);
    return (vela__rt__text){ room, (int64_t)len };
}

typedef struct vela__rt__writer {
    bool to_output;
    vela__rt__region* region;
    char* bytes;
    size_t len;
    size_t cap;
} vela__rt__writer;

#define VELA__RT__OUTPUT ((vela__rt__writer){ true, NULL, NULL, 0, 0 })
#define VELA__RT__BUILDER ((vela__rt__writer){ false, NULL, NULL, 0, 0 })
#define VELA__RT__BUILDER_IN(r) ((vela__rt__writer){ false, (r), NULL, 0, 0 })

static inline void vela__rt__writer_reserve(vela__rt__writer* w, size_t n) {
    if (w->to_output || w->cap - w->len >= n) {
        return;
    }
    if (w->len > SIZE_MAX / 2 || n > SIZE_MAX / 2 - w->len) {
        vela__rt__out_of_memory();
    }
    size_t need = w->len + n;
    size_t cap = w->cap < 64 ? 64 : w->cap;
    while (cap < need) {
        cap *= 2;
    }
    if (w->region != NULL) {
        vela__rt__region* r = w->region;
        vela__rt__region_alloc_lock(r);
        vela__rt__chunk* chunk = r->newest;
        if (w->bytes != NULL && chunk != NULL && w->bytes + w->cap == (char*)chunk->data + chunk->used) {
            size_t avail = chunk->size - chunk->used;
            size_t extra = cap - w->cap;
            if (extra <= avail) {
                chunk->used += extra;
                vela__rt__region_alloc_unlock(r);
                w->cap = cap;
                return;
            }
            if (r->fixed_cap > 0 && need - w->cap <= avail) {
                chunk->used += avail;
                vela__rt__region_alloc_unlock(r);
                w->cap += avail;
                return;
            }
        } else if (w->bytes == NULL && chunk != NULL) {
            size_t avail = chunk->size - chunk->used;
            if (cap <= avail) {
                w->bytes = (char*)chunk->data + chunk->used;
                chunk->used += cap;
                vela__rt__region_alloc_unlock(r);
                w->cap = cap;
                return;
            }
            if (r->fixed_cap > 0 && need <= avail) {
                w->bytes = (char*)chunk->data + chunk->used;
                chunk->used += avail;
                vela__rt__region_alloc_unlock(r);
                w->cap = avail;
                return;
            }
        }
        vela__rt__region_alloc_unlock(r);
        size_t chunk_cap = cap;
        if (r->fixed_cap == 0) {
            size_t header = sizeof(vela__rt__chunk);
            if (cap <= VELA__RT__CHUNK_MAX - header) {
                size_t total = VELA__RT__CHUNK_FIRST;
                size_t need_total = cap + header;
                while (total < need_total && total < VELA__RT__CHUNK_MAX) {
                    total *= 2;
                }
                chunk_cap = total - header;
            }
        }
        char* grown = vela__rt__region_grow_newest(r, cap, chunk_cap);
        if (w->len > 0) {
            memcpy(grown, w->bytes, w->len);
        }
        w->bytes = grown;
        w->cap = cap;
        return;
    }
    char* grown = realloc(w->bytes, cap);
    if (grown == NULL) {
        vela__rt__out_of_memory();
    }
    w->bytes = grown;
    w->cap = cap;
}

static inline void vela__rt__put(vela__rt__writer* w, const char* bytes, size_t n) {
    if (n == 0) {
        return;
    }
    if (w->to_output) {
        fwrite(bytes, 1, n, stdout);
        return;
    }
    if (w->cap - w->len < n) {
        vela__rt__writer_reserve(w, n);
    }
    memcpy(w->bytes + w->len, bytes, n);
    w->len += n;
}

#define VELA__RT__PUT(w, literal) vela__rt__put((w), (literal), sizeof(literal) - 1)

static inline void vela__rt__put_int(vela__rt__writer* w, int64_t x) {
    if (!w->to_output) {
        if (w->cap - w->len < 24) {
            vela__rt__writer_reserve(w, 24);
        }
        w->len += vela__rt__fmt_i64(w->bytes + w->len, x);
        return;
    }
    char room[VELA__RT__NUMBER_ROOM];
    size_t n = vela__rt__fmt_i64(room, x);
    (void)fwrite(room, 1, n, stdout);
}

static inline void vela__rt__put_uint(vela__rt__writer* w, uint64_t x) {
    if (!w->to_output) {
        if (w->cap - w->len < 24) {
            vela__rt__writer_reserve(w, 24);
        }
        w->len += vela__rt__fmt_u64(w->bytes + w->len, x);
        return;
    }
    char room[VELA__RT__NUMBER_ROOM];
    size_t n = vela__rt__fmt_u64(room, x);
    (void)fwrite(room, 1, n, stdout);
}

static inline void vela__rt__put_float(vela__rt__writer* w, double x) {
    char room[VELA__RT__NUMBER_ROOM];
    vela__rt__text t = vela__rt__float_view(room, x);
    vela__rt__put(w, t.bytes, (size_t)t.len);
}

static inline void vela__rt__put_bool(vela__rt__writer* w, bool x) {
    if (x) {
        VELA__RT__PUT(w, "true");
    } else {
        VELA__RT__PUT(w, "false");
    }
}

static inline void vela__rt__put_text(vela__rt__writer* w, vela__rt__text x) {
    vela__rt__put(w, x.bytes, x.len < 0 ? 0 : (size_t)x.len);
}

/* Escapes '{' alongside quotes/backslashes so printed text remains a valid Vela literal. */
static inline const char* vela__rt__quoted_escape(uint8_t c) {
    switch (c) {
    case '"': return "\\\"";
    case '\\': return "\\\\";
    case '\n': return "\\n";
    case '\t': return "\\t";
    case '\r': return "\\r";
    case '\0': return "\\0";
    case '{': return "\\{";
    case '}': return "\\}";
    default: return NULL;
    }
}

static inline void vela__rt__put_quoted(vela__rt__writer* w, vela__rt__text x) {
    static const uint8_t needs_escape[256] = {
        ['"'] = 1, ['\\'] = 1, ['\n'] = 1, ['\t'] = 1,
        ['\r'] = 1, ['\0'] = 1, ['{'] = 1, ['}'] = 1
    };
    VELA__RT__PUT(w, "\"");
    const uint8_t* bytes = (const uint8_t*)x.bytes;
    size_t len = x.len < 0 ? 0 : (size_t)x.len;
    size_t from = 0;
    size_t i = 0;
    while (i < len) {
        if (!needs_escape[bytes[i]]) {
            i++;
            continue;
        }
        if (i > from) {
            vela__rt__put(w, x.bytes + from, i - from);
        }
        vela__rt__put(w, vela__rt__quoted_escape(bytes[i]), 2);
        i++;
        from = i;
    }
    if (len > from) {
        vela__rt__put(w, x.bytes + from, len - from);
    }
    VELA__RT__PUT(w, "\"");
}

/* Writes control and non-ASCII bytes as char(n) to keep printed representations ASCII. */
static inline void vela__rt__put_char(vela__rt__writer* w, uint8_t c) {
    const char* escape = NULL;
    switch (c) {
    case '\'': escape = "'\\''"; break;
    case '\\': escape = "'\\\\'"; break;
    case '\n': escape = "'\\n'"; break;
    case '\t': escape = "'\\t'"; break;
    case '\r': escape = "'\\r'"; break;
    case '\0': escape = "'\\0'"; break;
    default: break;
    }
    if (escape != NULL) {
        vela__rt__put(w, escape, 4);
        return;
    }
    if (c < 32 || c >= 127) {
        char room[16];
        int len = snprintf(room, sizeof room, "char(%u)", (unsigned)c);
        vela__rt__put(w, room, (size_t)len);
        return;
    }
    char quoted[3] = { '\'', (char)c, '\'' };
    vela__rt__put(w, quoted, 3);
}

static inline void vela__rt__put_address(vela__rt__writer* w, const void* p) {
    char room[VELA__RT__NUMBER_ROOM];
    int len = snprintf(room, sizeof room, "0x%llx", (unsigned long long)(uintptr_t)p);
    vela__rt__put(w, room, (size_t)len);
}

static inline vela__rt__text vela__rt__built(vela__rt__writer* w, vela__rt__region* r) {
    if (w->region == r) {
        if (w->bytes == NULL) {
            w->len = w->cap = 0;
            return (vela__rt__text){ "", 0 };
        }
        vela__rt__region_alloc_lock(r);
        vela__rt__chunk* chunk = r->newest;
        if (chunk != NULL && w->bytes + w->cap == (char*)chunk->data + chunk->used) {
            chunk->used -= (w->cap - w->len);
        }
        vela__rt__region_alloc_unlock(r);
        vela__rt__text t = w->len == 0 ? (vela__rt__text){ "", 0 } : (vela__rt__text){ w->bytes, (int64_t)w->len };
        w->bytes = NULL;
        w->len = w->cap = 0;
        return t;
    }
    vela__rt__text t = vela__rt__text_in(r, w->bytes == NULL ? "" : w->bytes, w->len);
    if (w->region == NULL) {
        free(w->bytes);
    }
    w->bytes = NULL;
    w->len = w->cap = 0;
    return t;
}

/* Returns the length of the leading RFC 8259 plain-byte run (no '"', '\\', or < 0x20).
   Cross-byte borrow in SWAR may stop one word early; the byte tail guarantees exactness. */
static inline size_t vela__rt__json_plain_len(const char* bytes, size_t len) {
    size_t i = 0;
    while (len - i >= 8) {
        uint64_t v;
        memcpy(&v, bytes + i, 8);
        uint64_t lt_space = (v - UINT64_C(0x2020202020202020)) & ~v & UINT64_C(0x8080808080808080);
        uint64_t xq = v ^ UINT64_C(0x2222222222222222);
        uint64_t has_quote = (xq - UINT64_C(0x0101010101010101)) & ~xq & UINT64_C(0x8080808080808080);
        uint64_t xb = v ^ UINT64_C(0x5c5c5c5c5c5c5c5c);
        uint64_t has_slash = (xb - UINT64_C(0x0101010101010101)) & ~xb & UINT64_C(0x8080808080808080);
        uint64_t mask = lt_space | has_quote | has_slash;
        if (mask != 0) {
#if defined(__BYTE_ORDER__) && __BYTE_ORDER__ == __ORDER_LITTLE_ENDIAN__
            return i + (size_t)(vela__rt__map_ctz64(mask) >> 3);
#else
            break;
#endif
        }
        i += 8;
    }
    while (i < len) {
        uint8_t c = (uint8_t)bytes[i];
        if (c < 0x20 || c == '"' || c == '\\') {
            break;
        }
        i++;
    }
    return i;
}

static inline int64_t vela__rt__json_plain_end(vela__rt__text raw, int64_t pos) {
    if (pos < 0 || pos >= raw.len) {
        return pos;
    }
    return pos + (int64_t)vela__rt__json_plain_len(raw.bytes + pos, (size_t)(raw.len - pos));
}

/* Escapes a string according to RFC 8259 JSON format. */
static inline void vela__rt__put_json_text(vela__rt__writer* w, vela__rt__text x) {
    static const char hex[] = "0123456789abcdef";
    VELA__RT__PUT(w, "\"");
    size_t i = 0;
    size_t len = x.len < 0 ? 0 : (size_t)x.len;
    while (i < len) {
        size_t plain = vela__rt__json_plain_len(x.bytes + i, len - i);
        if (plain > 0) {
            vela__rt__put(w, x.bytes + i, plain);
            i += plain;
            if (i >= len) {
                break;
            }
        }
        uint8_t c = (uint8_t)x.bytes[i];
        const char* escape = NULL;
        switch (c) {
        case '"': escape = "\\\""; break;
        case '\\': escape = "\\\\"; break;
        case '\n': escape = "\\n"; break;
        case '\t': escape = "\\t"; break;
        case '\r': escape = "\\r"; break;
        case '\b': escape = "\\b"; break;
        case '\f': escape = "\\f"; break;
        default: break;
        }
        if (escape != NULL) {
            vela__rt__put(w, escape, 2);
        } else {
            /* The other control characters (< 0x20) have no short escape. */
            char code[6] = { '\\', 'u', '0', '0', hex[(c >> 4) & 0x0fu], hex[c & 0x0fu] };
            vela__rt__put(w, code, 6);
        }
        i++;
    }
    VELA__RT__PUT(w, "\"");
}

/* A float as JSON: the fewest digits that read back as the same number (as a 32-bit float
   when `single`), and null for nan and the infinities, which JSON has no numbers for. */
static inline vela__rt__text vela__rt__json_float_view(char* room, double x, bool single) {
    if (!isfinite(x)) {
        return VELA__RT__TEXT("null");
    }
    if (x == 0.0) {
        return signbit(x) ? VELA__RT__TEXT("-0") : VELA__RT__TEXT("0");
    }
    /* Below 1e6, `%.*g` prints exact integers identically to base-10 integer formatting. */
    if (x > -1000000.0 && x < 1000000.0) {
        int64_t whole = (int64_t)x;
        if ((double)whole == x) {
            return vela__rt__int_view(room, whole);
        }
    }
    int len = 0;
    for (int digits = single ? 6 : 15; digits <= (single ? 9 : 17); digits++) {
        len = snprintf(room, VELA__RT__NUMBER_ROOM, "%.*g", digits, x);
        double back = strtod(room, NULL);
        if (single ? (float)back == (float)x : back == x) {
            break;
        }
    }
    return (vela__rt__text){ room, (int64_t)len };
}

static inline void vela__rt__put_json_float(vela__rt__writer* w, double x, bool single) {
    char room[VELA__RT__NUMBER_ROOM];
    vela__rt__text t = vela__rt__json_float_view(room, x, single);
    vela__rt__put(w, t.bytes, (size_t)t.len);
}

static inline vela__rt__text vela__rt__json_float(vela__rt__region* r, double x) {
    char room[VELA__RT__NUMBER_ROOM];
    vela__rt__text t = vela__rt__json_float_view(room, x, false);
    return vela__rt__text_in(r, t.bytes, (size_t)t.len);
}

static inline vela__rt__text vela__rt__json_float32(vela__rt__region* r, float x) {
    char room[VELA__RT__NUMBER_ROOM];
    vela__rt__text t = vela__rt__json_float_view(room, x, true);
    return vela__rt__text_in(r, t.bytes, (size_t)t.len);
}

static inline vela__rt__text vela__rt__json_text(vela__rt__region* r, vela__rt__text x) {
    vela__rt__writer w = VELA__RT__BUILDER_IN(r);
    size_t len = x.len < 0 ? 0 : (size_t)x.len;
    if (len <= SIZE_MAX - 2) {
        vela__rt__writer_reserve(&w, len + 2);
    }
    vela__rt__put_json_text(&w, x);
    return vela__rt__built(&w, r);
}

static inline void vela__rt__put_json_char(vela__rt__writer* w, uint8_t c) {
    char buf[1] = { (char)c };
    vela__rt__text t = { .bytes = buf, .len = 1 };
    vela__rt__put_json_text(w, t);
}

static inline vela__rt__text vela__rt__json_char(vela__rt__region* r, uint8_t c) {
    char buf[1] = { (char)c };
    vela__rt__text t = { .bytes = buf, .len = 1 };
    return vela__rt__json_text(r, t);
}

/* Iterative worklist + address table preserves aliasing and cycles without recursing on C stack. */

struct vela__rt__copy;

typedef void vela__rt__fix(struct vela__rt__copy* c, void* value);

typedef struct vela__rt__copied {
    const void* from;
    void* to;
} vela__rt__copied;

typedef struct vela__rt__pending {
    void* value;
    vela__rt__fix* fix;
} vela__rt__pending;

typedef struct vela__rt__copy {
    vela__rt__region* r;
    /* Open-addressed table; NULL `from` marks empty slots and capacity is 0 or a power of two. */
    vela__rt__copied* table;
    size_t capacity;
    size_t count;
    vela__rt__pending* pending;
    size_t waiting;
    size_t room;
} vela__rt__copy;

static inline vela__rt__text vela__rt__copy_text(vela__rt__copy* c, vela__rt__text text) {
    char* copy = vela__rt__region_alloc(c->r, (size_t)text.len, 1);
    if (text.len > 0) {
        memcpy(copy, text.bytes, (size_t)text.len);
    }
    return (vela__rt__text){ copy, text.len };
}

static inline void* vela__rt__copy_items(vela__rt__copy* c, const void* items, int64_t len, size_t size, size_t align) {
    if (len == 0) {
        return vela__rt__no_items();
    }
    /* Existing slice guarantees len * size cannot overflow size_t. */
    void* copy = vela__rt__region_alloc(c->r, (size_t)len * size, align);
    memcpy(copy, items, (size_t)len * size);
    return copy;
}

static inline size_t vela__rt__copy_slot(const void* from, size_t capacity) {
    uint64_t hash = (uint64_t)(uintptr_t)from * UINT64_C(0x9E3779B97F4A7C15);
    return (size_t)(hash >> 32) & (capacity - 1);
}

static inline void vela__rt__copy_grow(vela__rt__copy* c) {
    size_t capacity = c->capacity == 0 ? 64 : c->capacity;
    if (c->capacity != 0) {
        if (capacity > SIZE_MAX / 2 / sizeof(vela__rt__copied)) {
            vela__rt__out_of_memory();
        }
        capacity *= 2;
    }
    vela__rt__copied* table = calloc(capacity, sizeof(vela__rt__copied));
    if (table == NULL) {
        vela__rt__out_of_memory();
    }
    for (size_t i = 0; i < c->capacity; i++) {
        if (c->table[i].from != NULL) {
            size_t slot = vela__rt__copy_slot(c->table[i].from, capacity);
            while (table[slot].from != NULL) {
                slot = (slot + 1) & (capacity - 1);
            }
            table[slot] = c->table[i];
        }
    }
    free(c->table);
    c->table = table;
    c->capacity = capacity;
}

static inline void* vela__rt__copy_pointer(vela__rt__copy* c, const void* from, size_t size, size_t align, vela__rt__fix* fix) {
    if (from == NULL) {
        return NULL;
    }
    if (2 * (c->count + 1) > c->capacity) {
        vela__rt__copy_grow(c);
    }
    size_t slot = vela__rt__copy_slot(from, c->capacity);
    while (c->table[slot].from != NULL) {
        if (c->table[slot].from == from) {
            return c->table[slot].to;
        }
        slot = (slot + 1) & (c->capacity - 1);
    }
    void* to = vela__rt__region_alloc(c->r, size, align);
    memcpy(to, from, size);
    c->table[slot] = (vela__rt__copied){ .from = from, .to = to };
    c->count++;
    if (fix != NULL) {
        if (c->waiting == c->room) {
            size_t room = c->room == 0 ? 64 : c->room;
            if (c->room != 0) {
                if (room > SIZE_MAX / 2 / sizeof(vela__rt__pending)) {
                    vela__rt__out_of_memory();
                }
                room *= 2;
            }
            vela__rt__pending* pending = realloc(c->pending, room * sizeof(vela__rt__pending));
            if (pending == NULL) {
                vela__rt__out_of_memory();
            }
            c->pending = pending;
            c->room = room;
        }
        c->pending[c->waiting++] = (vela__rt__pending){ .value = to, .fix = fix };
    }
    return to;
}

static inline void vela__rt__copy_finish(vela__rt__copy* c) {
    while (c->waiting > 0) {
        vela__rt__pending next = c->pending[--c->waiting];
        next.fix(c, next.value);
    }
    free(c->table);
    free(c->pending);
}

/* Flushes stdout before prompting; strips CR/LF and preserves interior NUL bytes. */
static inline bool vela__rt__read_line(vela__rt__text prompt, char** bytes, size_t* size) {
    fwrite(prompt.bytes, 1, (size_t)prompt.len, stdout);
    fflush(stdout);
    size_t capacity = 128;
    size_t held = 0;
    char* buffer = malloc(capacity);
    if (buffer == NULL) {
        vela__rt__out_of_memory();
    }
    int c;
    while ((c = getchar()) != EOF && c != '\n') {
        if (held + 1 == capacity) {
            if (capacity > SIZE_MAX / 2) {
                free(buffer);
                vela__rt__out_of_memory();
            }
            char* bigger = realloc(buffer, capacity * 2);
            if (bigger == NULL) {
                free(buffer);
                vela__rt__out_of_memory();
            }
            buffer = bigger;
            capacity *= 2;
        }
        buffer[held++] = (char)c;
    }
    if (c == EOF && held == 0) {
        free(buffer);
        return false;
    }
    if (held > 0 && buffer[held - 1] == '\r') {
        held--;
    }
    *bytes = buffer;
    *size = held;
    return true;
}

static inline bool vela__rt__scan(vela__rt__region* r, vela__rt__text prompt, vela__rt__text* line) {
    char* buffer = NULL;
    size_t size = 0;
    if (!vela__rt__read_line(prompt, &buffer, &size)) {
        return false;
    }
    char* bytes = vela__rt__region_alloc(r, size, 1);
    memcpy(bytes, buffer, size);
    free(buffer);
    *line = (vela__rt__text){ bytes, (int64_t)size };
    return true;
}

static inline int vela__rt__int_of_input(vela__rt__text prompt, int64_t* value) {
    char* buffer = NULL;
    size_t size = 0;
    if (!vela__rt__read_line(prompt, &buffer, &size)) {
        return VELA__RT__READ_ENDED;
    }
    int read = vela__rt__int_of_text((vela__rt__text){ buffer, (int64_t)size }, value);
    free(buffer);
    return read;
}

static inline int vela__rt__unit_of_text(vela__rt__text t, uint8_t* value) {
    int64_t whole = 0;
    int read = vela__rt__int_of_text(t, &whole);
    if (read != VELA__RT__READ_OK) {
        return read;
    }
    if (whole < 0 || whole > 255) {
        return VELA__RT__READ_TOO_LARGE;
    }
    *value = (uint8_t)whole;
    return VELA__RT__READ_OK;
}

static inline int vela__rt__unit_of_input(vela__rt__text prompt, uint8_t* value) {
    char* buffer = NULL;
    size_t size = 0;
    if (!vela__rt__read_line(prompt, &buffer, &size)) {
        return VELA__RT__READ_ENDED;
    }
    int read = vela__rt__unit_of_text((vela__rt__text){ buffer, (int64_t)size }, value);
    free(buffer);
    return read;
}

static inline int vela__rt__float_of_input(vela__rt__text prompt, double* value) {
    char* buffer = NULL;
    size_t size = 0;
    if (!vela__rt__read_line(prompt, &buffer, &size)) {
        return VELA__RT__READ_ENDED;
    }
    int read = vela__rt__float_of_text((vela__rt__text){ buffer, (int64_t)size }, value);
    free(buffer);
    return read;
}

static inline int vela__rt__int8_of_text(vela__rt__text t, int8_t* value) {
    int64_t whole = 0;
    int read = vela__rt__int_of_text(t, &whole);
    if (read != VELA__RT__READ_OK) {
        return read;
    }
    if (whole < -128 || whole > 127) {
        return VELA__RT__READ_TOO_LARGE;
    }
    *value = (int8_t)whole;
    return VELA__RT__READ_OK;
}

static inline int vela__rt__int8_of_input(vela__rt__text prompt, int8_t* value) {
    char* buffer = NULL;
    size_t size = 0;
    if (!vela__rt__read_line(prompt, &buffer, &size)) {
        return VELA__RT__READ_ENDED;
    }
    int read = vela__rt__int8_of_text((vela__rt__text){ buffer, (int64_t)size }, value);
    free(buffer);
    return read;
}

static inline int vela__rt__int16_of_text(vela__rt__text t, int16_t* value) {
    int64_t whole = 0;
    int read = vela__rt__int_of_text(t, &whole);
    if (read != VELA__RT__READ_OK) {
        return read;
    }
    if (whole < -32768 || whole > 32767) {
        return VELA__RT__READ_TOO_LARGE;
    }
    *value = (int16_t)whole;
    return VELA__RT__READ_OK;
}

static inline int vela__rt__int16_of_input(vela__rt__text prompt, int16_t* value) {
    char* buffer = NULL;
    size_t size = 0;
    if (!vela__rt__read_line(prompt, &buffer, &size)) {
        return VELA__RT__READ_ENDED;
    }
    int read = vela__rt__int16_of_text((vela__rt__text){ buffer, (int64_t)size }, value);
    free(buffer);
    return read;
}

static inline int vela__rt__int32_of_text(vela__rt__text t, int32_t* value) {
    int64_t whole = 0;
    int read = vela__rt__int_of_text(t, &whole);
    if (read != VELA__RT__READ_OK) {
        return read;
    }
    if (whole < -2147483648LL || whole > 2147483647LL) {
        return VELA__RT__READ_TOO_LARGE;
    }
    *value = (int32_t)whole;
    return VELA__RT__READ_OK;
}

static inline int vela__rt__int32_of_input(vela__rt__text prompt, int32_t* value) {
    char* buffer = NULL;
    size_t size = 0;
    if (!vela__rt__read_line(prompt, &buffer, &size)) {
        return VELA__RT__READ_ENDED;
    }
    int read = vela__rt__int32_of_text((vela__rt__text){ buffer, (int64_t)size }, value);
    free(buffer);
    return read;
}

static inline int vela__rt__uint16_of_text(vela__rt__text t, uint16_t* value) {
    int64_t whole = 0;
    int read = vela__rt__int_of_text(t, &whole);
    if (read != VELA__RT__READ_OK) {
        return read;
    }
    if (whole < 0 || whole > 65535) {
        return VELA__RT__READ_TOO_LARGE;
    }
    *value = (uint16_t)whole;
    return VELA__RT__READ_OK;
}

static inline int vela__rt__uint16_of_input(vela__rt__text prompt, uint16_t* value) {
    char* buffer = NULL;
    size_t size = 0;
    if (!vela__rt__read_line(prompt, &buffer, &size)) {
        return VELA__RT__READ_ENDED;
    }
    int read = vela__rt__uint16_of_text((vela__rt__text){ buffer, (int64_t)size }, value);
    free(buffer);
    return read;
}

static inline int vela__rt__uint32_of_text(vela__rt__text t, uint32_t* value) {
    int64_t whole = 0;
    int read = vela__rt__int_of_text(t, &whole);
    if (read != VELA__RT__READ_OK) {
        return read;
    }
    if (whole < 0 || whole > 4294967295LL) {
        return VELA__RT__READ_TOO_LARGE;
    }
    *value = (uint32_t)whole;
    return VELA__RT__READ_OK;
}

static inline int vela__rt__uint32_of_input(vela__rt__text prompt, uint32_t* value) {
    char* buffer = NULL;
    size_t size = 0;
    if (!vela__rt__read_line(prompt, &buffer, &size)) {
        return VELA__RT__READ_ENDED;
    }
    int read = vela__rt__uint32_of_text((vela__rt__text){ buffer, (int64_t)size }, value);
    free(buffer);
    return read;
}

static inline int vela__rt__uint64_of_text(vela__rt__text t, uint64_t* value) {
    int64_t whole = 0;
    int read = vela__rt__int_of_text(t, &whole);
    if (read != VELA__RT__READ_OK) {
        return read;
    }
    if (whole < 0) {
        return VELA__RT__READ_TOO_LARGE;
    }
    *value = (uint64_t)whole;
    return VELA__RT__READ_OK;
}

static inline int vela__rt__uint64_of_input(vela__rt__text prompt, uint64_t* value) {
    char* buffer = NULL;
    size_t size = 0;
    if (!vela__rt__read_line(prompt, &buffer, &size)) {
        return VELA__RT__READ_ENDED;
    }
    int read = vela__rt__uint64_of_text((vela__rt__text){ buffer, (int64_t)size }, value);
    free(buffer);
    return read;
}

static inline int vela__rt__float32_of_text(vela__rt__text t, float* value) {
    double whole = 0.0;
    int read = vela__rt__float_of_text(t, &whole);
    if (read != VELA__RT__READ_OK) {
        return read;
    }
    *value = (float)whole;
    return VELA__RT__READ_OK;
}

static inline int vela__rt__float32_of_input(vela__rt__text prompt, float* value) {
    char* buffer = NULL;
    size_t size = 0;
    if (!vela__rt__read_line(prompt, &buffer, &size)) {
        return VELA__RT__READ_ENDED;
    }
    int read = vela__rt__float32_of_text((vela__rt__text){ buffer, (int64_t)size }, value);
    free(buffer);
    return read;
}

#if VELA_RT_NEED_FILES || VELA_RT_NEED_SYS
/* Caller-freed NUL-terminated copy; returns NULL if path contains interior '\0'. */
static inline char* vela__rt__path_of(vela__rt__text path) {
    if (memchr(path.bytes, '\0', (size_t)path.len) != NULL) {
        return NULL;
    }
    char* name = malloc((size_t)path.len + 1);
    if (name == NULL) {
        vela__rt__out_of_memory();
    }
    memcpy(name, path.bytes, (size_t)path.len);
    name[path.len] = '\0';
    return name;
}
#endif

#if VELA_RT_NEED_FILES
/* C11 lacks stat; read one byte because fopen succeeds on directories on some systems. */
static inline bool vela__rt__files_path_exists(vela__rt__text path) {
    char* name = vela__rt__path_of(path);
    if (name == NULL) {
        return false;
    }
    FILE* file = fopen(name, "rb");
    free(name);
    if (file == NULL) {
        return false;
    }
    bool readable = getc(file) != EOF || !ferror(file);
    fclose(file);
    return readable;
}

/* Handles pack slot index + generation so reused or region-closed handles report NotOpen. */
enum {
    VELA__RT__FILE_OK = 0,
    VELA__RT__FILE_NOT_FOUND = 1,
    VELA__RT__FILE_NOT_ALLOWED = 2,
    VELA__RT__FILE_ALREADY_OPEN = 3,
    VELA__RT__FILE_NOT_OPEN = 4,
    VELA__RT__FILE_WRONG_MODE = 5,
    VELA__RT__FILE_FAILED = 6,
    VELA__RT__FILE_ENDED = 7
};

/* Tracks last I/O mode because C stdio requires a seek when switching between read and write.
   Slots live in a static page directory with an O(1) free list and atomic pin counts (matching
   the channel and socket tables) so concurrent rush file I/O never races on table growth or close. */
enum { VELA__RT__MODE_READ, VELA__RT__MODE_WRITE, VELA__RT__MODE_APPEND, VELA__RT__MODE_READ_WRITE };
enum { VELA__RT__DID_NOTHING, VELA__RT__DID_READ, VELA__RT__DID_WRITE };

#define VELA__RT__FILE_PAGE_SLOTS 256u
#define VELA__RT__FILE_PAGE_COUNT 4096u
#define VELA__RT__FILE_SLOT_COUNT ((size_t)VELA__RT__FILE_PAGE_SLOTS * (size_t)VELA__RT__FILE_PAGE_COUNT)
/* Pack [31-bit generation | 1-bit destroying | 32-bit pins] into one atomic word to eliminate close ABA. */
#define VELA__RT__FILE_SLOT_GEN_SHIFT 33u
#define VELA__RT__FILE_SLOT_DESTROYING (UINT64_C(1) << 32)
#define VELA__RT__FILE_SLOT_PIN_MASK UINT64_C(0xffffffff)

typedef struct vela__rt__file_slot {
    _Atomic(FILE*) file;
    _Atomic uint64_t state;
    size_t next_free;
    int mode;
    _Atomic int did;
} vela__rt__file_slot;

typedef struct vela__rt__file_table {
    size_t next_page;
    size_t free_head;
    pthread_mutex_t lock;
} vela__rt__file_table;

static _Atomic(vela__rt__file_slot*) vela__rt__global_file_pages[VELA__RT__FILE_PAGE_COUNT];
static _Thread_local int64_t vela__rt__file_last_status = VELA__RT__FILE_OK;

static inline vela__rt__file_table* vela__rt__files(void) {
    static vela__rt__file_table table = { 0, (size_t)-1, PTHREAD_MUTEX_INITIALIZER };
    return &table;
}

static inline uint32_t vela__rt__file_next_gen(uint32_t gen) {
    /* Keep generations in 1..0x7fffffff so signed int64_t handles stay strictly positive. */
    gen++;
    if (gen == 0 || gen > 0x7fffffffu) {
        return 1u;
    }
    return gen;
}

static inline vela__rt__file_slot* vela__rt__file_slot_at(size_t index) {
    if (index >= VELA__RT__FILE_SLOT_COUNT) {
        return NULL;
    }
    vela__rt__file_slot* page = atomic_load_explicit(
        &vela__rt__global_file_pages[index / VELA__RT__FILE_PAGE_SLOTS],
        memory_order_acquire
    );
    if (page == NULL) {
        return NULL;
    }
    return &page[index % VELA__RT__FILE_PAGE_SLOTS];
}

/* Caller holds table->lock and table->free_head == (size_t)-1. */
static inline void vela__rt__file_add_page_locked(vela__rt__file_table* table) {
    if (table->next_page >= VELA__RT__FILE_PAGE_COUNT) {
        pthread_mutex_unlock(&table->lock);
        vela__rt__out_of_memory();
    }
    size_t page_index = table->next_page;
    vela__rt__file_slot* page = (vela__rt__file_slot*)calloc(
        VELA__RT__FILE_PAGE_SLOTS, sizeof(vela__rt__file_slot)
    );
    if (page == NULL) {
        pthread_mutex_unlock(&table->lock);
        vela__rt__out_of_memory();
    }
    size_t base = page_index * VELA__RT__FILE_PAGE_SLOTS;
    for (size_t i = 0; i < VELA__RT__FILE_PAGE_SLOTS; i++) {
        atomic_init(&page[i].file, NULL);
        atomic_init(&page[i].state, VELA__RT__FILE_SLOT_DESTROYING);
        atomic_init(&page[i].did, VELA__RT__DID_NOTHING);
        page[i].next_free = i + 1 < VELA__RT__FILE_PAGE_SLOTS ? base + i + 1 : table->free_head;
    }
    table->free_head = base;
    atomic_store_explicit(&vela__rt__global_file_pages[page_index], page, memory_order_release);
    table->next_page++;
}

static inline int64_t vela__rt__files_status(void) {
    return vela__rt__file_last_status;
}

static inline int64_t vela__rt__files_done(int64_t status) {
    vela__rt__file_last_status = status;
    return status;
}

static inline vela__rt__file_slot* vela__rt__file_pin(int64_t handle) {
    if (handle <= 0) {
        return NULL;
    }
    uint64_t raw = (uint64_t)handle;
    size_t index = (size_t)(uint32_t)raw;
    uint32_t generation = (uint32_t)(raw >> 32);
    if (generation == 0u || generation > 0x7fffffffu) {
        return NULL;
    }
    vela__rt__file_slot* slot = vela__rt__file_slot_at(index);
    if (slot == NULL) {
        return NULL;
    }
    uint64_t s = atomic_load_explicit(&slot->state, memory_order_acquire);
    for (;;) {
        if ((uint32_t)(s >> VELA__RT__FILE_SLOT_GEN_SHIFT) != generation ||
            (s & VELA__RT__FILE_SLOT_DESTROYING) != 0u ||
            (s & VELA__RT__FILE_SLOT_PIN_MASK) == VELA__RT__FILE_SLOT_PIN_MASK) {
            return NULL;
        }
        if (atomic_compare_exchange_weak_explicit(
                &slot->state, &s, s + 1u,
                memory_order_acq_rel, memory_order_acquire)) {
            break;
        }
    }
    return slot;
}

static inline void vela__rt__file_unpin(vela__rt__file_slot* slot) {
    atomic_fetch_sub_explicit(&slot->state, 1u, memory_order_release);
}

/* Uses POSIX ENOENT/EACCES when available with a C11 fallback. */
static inline int64_t vela__rt__files_why(int error) {
#ifdef ENOENT
    if (error == ENOENT) {
        return VELA__RT__FILE_NOT_FOUND;
    }
#endif
#ifdef EACCES
    if (error == EACCES) {
        return VELA__RT__FILE_NOT_ALLOWED;
    }
#endif
#ifdef EPERM
    if (error == EPERM) {
        return VELA__RT__FILE_NOT_ALLOWED;
    }
#endif
    (void)error;
    return VELA__RT__FILE_FAILED;
}

static inline int64_t vela__rt__files_open(vela__rt__text path, int64_t mode, vela__rt__region* within) {
    static const char* const how[] = { "rb", "wb", "ab", "r+b" };
    char* name = vela__rt__path_of(path);
    if (name == NULL || mode < 0 || mode > VELA__RT__MODE_READ_WRITE) {
        free(name);
        return -vela__rt__files_done(VELA__RT__FILE_NOT_FOUND);
    }
    errno = 0;
    FILE* file = fopen(name, how[mode]);
    int error = errno;
    free(name);
    if (file == NULL) {
        return -vela__rt__files_done(vela__rt__files_why(error));
    }
    if (mode == VELA__RT__MODE_READ || mode == VELA__RT__MODE_READ_WRITE) {
        int c = getc(file);
        if (c == EOF && ferror(file)) {
            fclose(file);
            return -vela__rt__files_done(VELA__RT__FILE_NOT_FOUND);
        }
        if (c != EOF) {
            ungetc(c, file);
        }
    }
    vela__rt__file_table* table = vela__rt__files();
    pthread_mutex_lock(&table->lock);
    if (table->free_head == (size_t)-1) {
        vela__rt__file_add_page_locked(table);
    }
    size_t index = table->free_head;
    vela__rt__file_slot* slot = vela__rt__file_slot_at(index);
    table->free_head = slot->next_free;
    pthread_mutex_unlock(&table->lock);

    uint64_t prev_state = atomic_load_explicit(&slot->state, memory_order_relaxed);
    uint32_t gen = vela__rt__file_next_gen((uint32_t)(prev_state >> VELA__RT__FILE_SLOT_GEN_SHIFT));
    slot->mode = (int)mode;
    atomic_store_explicit(&slot->did, VELA__RT__DID_NOTHING, memory_order_relaxed);
    atomic_store_explicit(&slot->file, file, memory_order_relaxed);
    atomic_store_explicit(&slot->state, (uint64_t)gen << VELA__RT__FILE_SLOT_GEN_SHIFT, memory_order_release);
    int64_t handle = (int64_t)(((uint64_t)gen << 32) | (uint64_t)index);
    vela__rt__region_add_closer(within, handle, NULL);
    vela__rt__files_done(VELA__RT__FILE_OK);
    return handle;
}

static inline bool vela__rt__files_is_open(int64_t handle) {
    vela__rt__file_slot* slot = vela__rt__file_pin(handle);
    if (slot == NULL) {
        return false;
    }
    vela__rt__file_unpin(slot);
    return true;
}

static inline int64_t vela__rt__files_close(int64_t handle) {
    if (handle <= 0) {
        return vela__rt__files_done(VELA__RT__FILE_NOT_OPEN);
    }
    uint64_t raw = (uint64_t)handle;
    size_t index = (size_t)(uint32_t)raw;
    uint32_t generation = (uint32_t)(raw >> 32);
    if (generation == 0u || generation > 0x7fffffffu) {
        return vela__rt__files_done(VELA__RT__FILE_NOT_OPEN);
    }
    vela__rt__file_slot* slot = vela__rt__file_slot_at(index);
    if (slot == NULL) {
        return vela__rt__files_done(VELA__RT__FILE_NOT_OPEN);
    }
    /* Claim exclusive destruction atomically with generation check so concurrent closes cannot ABA or double-close. */
    uint64_t s = atomic_load_explicit(&slot->state, memory_order_acquire);
    for (;;) {
        if ((uint32_t)(s >> VELA__RT__FILE_SLOT_GEN_SHIFT) != generation ||
            (s & VELA__RT__FILE_SLOT_DESTROYING) != 0u) {
            return vela__rt__files_done(VELA__RT__FILE_NOT_OPEN);
        }
        if (atomic_compare_exchange_weak_explicit(
                &slot->state, &s, s | VELA__RT__FILE_SLOT_DESTROYING,
                memory_order_acq_rel, memory_order_acquire)) {
            break;
        }
    }
    while ((atomic_load_explicit(&slot->state, memory_order_acquire) & VELA__RT__FILE_SLOT_PIN_MASK) != 0u) {
        sched_yield();
    }
    FILE* file = atomic_load_explicit(&slot->file, memory_order_relaxed);
    atomic_store_explicit(&slot->file, NULL, memory_order_relaxed);
    atomic_store_explicit(
        &slot->state,
        ((uint64_t)generation << VELA__RT__FILE_SLOT_GEN_SHIFT) | VELA__RT__FILE_SLOT_DESTROYING,
        memory_order_release
    );

    vela__rt__file_table* table = vela__rt__files();
    pthread_mutex_lock(&table->lock);
    slot->next_free = table->free_head;
    table->free_head = index;
    pthread_mutex_unlock(&table->lock);

    bool closed = fclose(file) == 0;
    return vela__rt__files_done(closed ? VELA__RT__FILE_OK : VELA__RT__FILE_FAILED);
}

/* Pins the handle and seeks between read/write per C stdio rules; callers must unpin. */
static inline vela__rt__file_slot* vela__rt__files_ready(int64_t handle, bool reading) {
    vela__rt__file_slot* slot = vela__rt__file_pin(handle);
    if (slot == NULL) {
        vela__rt__files_done(VELA__RT__FILE_NOT_OPEN);
        return NULL;
    }
    bool can = reading ? slot->mode == VELA__RT__MODE_READ || slot->mode == VELA__RT__MODE_READ_WRITE : slot->mode != VELA__RT__MODE_READ;
    if (!can) {
        vela__rt__file_unpin(slot);
        vela__rt__files_done(VELA__RT__FILE_WRONG_MODE);
        return NULL;
    }
    int doing = reading ? VELA__RT__DID_READ : VELA__RT__DID_WRITE;
    int prev = atomic_exchange_explicit(&slot->did, doing, memory_order_acq_rel);
    if (prev != VELA__RT__DID_NOTHING && prev != doing) {
        fseek(atomic_load_explicit(&slot->file, memory_order_relaxed), 0, SEEK_CUR);
    }
    vela__rt__files_done(VELA__RT__FILE_OK);
    return slot;
}

static inline bool vela__rt__files_gather(FILE* file, bool line, char** bytes, size_t* size) {
    size_t capacity = 128;
    size_t held = 0;
    char* buffer = malloc(capacity);
    if (buffer == NULL) {
        vela__rt__out_of_memory();
    }
    int c = EOF;
    bool any = false;
    while ((c = getc(file)) != EOF) {
        any = true;
        if (line && c == '\n') {
            break;
        }
        if (held + 1 == capacity) {
            if (capacity > SIZE_MAX / 2) {
                free(buffer);
                vela__rt__out_of_memory();
            }
            char* bigger = realloc(buffer, capacity * 2);
            if (bigger == NULL) {
                free(buffer);
                vela__rt__out_of_memory();
            }
            buffer = bigger;
            capacity *= 2;
        }
        buffer[held++] = (char)c;
    }
    if (line && held > 0 && buffer[held - 1] == '\r') {
        held--;
    }
    *bytes = buffer;
    *size = held;
    return any;
}

static inline vela__rt__text vela__rt__files_read(int64_t handle, vela__rt__region* into) {
    vela__rt__file_slot* slot = vela__rt__files_ready(handle, true);
    if (slot == NULL) {
        return (vela__rt__text){ "", 0 };
    }
    FILE* file = atomic_load_explicit(&slot->file, memory_order_relaxed);
    char* bytes = NULL;
    size_t size = 0;
    vela__rt__files_gather(file, false, &bytes, &size);
    vela__rt__text text = vela__rt__text_in(into, bytes, size);
    free(bytes);
    if (ferror(file)) {
        clearerr(file);
        vela__rt__files_done(VELA__RT__FILE_FAILED);
    }
    vela__rt__file_unpin(slot);
    return text;
}

static inline vela__rt__text vela__rt__files_line(int64_t handle, vela__rt__region* into) {
    vela__rt__file_slot* slot = vela__rt__files_ready(handle, true);
    if (slot == NULL) {
        return (vela__rt__text){ "", 0 };
    }
    FILE* file = atomic_load_explicit(&slot->file, memory_order_relaxed);
    char* bytes = NULL;
    size_t size = 0;
    bool any = vela__rt__files_gather(file, true, &bytes, &size);
    vela__rt__text text = vela__rt__text_in(into, bytes, size);
    free(bytes);
    if (ferror(file)) {
        clearerr(file);
        vela__rt__files_done(VELA__RT__FILE_FAILED);
    } else if (!any) {
        vela__rt__files_done(VELA__RT__FILE_ENDED);
    }
    vela__rt__file_unpin(slot);
    return text;
}

static inline int64_t vela__rt__files_write(int64_t handle, vela__rt__text text) {
    vela__rt__file_slot* slot = vela__rt__files_ready(handle, false);
    if (slot == NULL) {
        return vela__rt__files_status();
    }
    FILE* file = atomic_load_explicit(&slot->file, memory_order_relaxed);
    size_t wrote = fwrite(text.bytes, 1, (size_t)text.len, file);
    vela__rt__file_unpin(slot);
    return vela__rt__files_done(wrote == (size_t)text.len ? VELA__RT__FILE_OK : VELA__RT__FILE_FAILED);
}

static inline bool vela__rt__files_ended(int64_t handle) {
    vela__rt__file_slot* slot = vela__rt__file_pin(handle);
    if (slot == NULL) {
        return true;
    }
    if (slot->mode != VELA__RT__MODE_READ && slot->mode != VELA__RT__MODE_READ_WRITE) {
        vela__rt__file_unpin(slot);
        return true;
    }
    FILE* file = atomic_load_explicit(&slot->file, memory_order_relaxed);
    if (atomic_exchange_explicit(&slot->did, VELA__RT__DID_READ, memory_order_acq_rel) == VELA__RT__DID_WRITE) {
        fseek(file, 0, SEEK_CUR);
    }
    int c = getc(file);
    if (c == EOF) {
        clearerr(file);
        vela__rt__file_unpin(slot);
        return true;
    }
    ungetc(c, file);
    vela__rt__file_unpin(slot);
    return false;
}

static inline int64_t vela__rt__files_size(vela__rt__text path, int64_t handle) {
    vela__rt__file_slot* slot = vela__rt__file_pin(handle);
    FILE* file = slot != NULL ? atomic_load_explicit(&slot->file, memory_order_relaxed) : NULL;
    long at = 0;
    if (file != NULL) {
        fflush(file);
        at = ftell(file);
    } else {
        char* name = vela__rt__path_of(path);
        if (name == NULL) {
            return -vela__rt__files_done(VELA__RT__FILE_NOT_FOUND);
        }
        errno = 0;
        file = fopen(name, "rb");
        int error = errno;
        free(name);
        if (file == NULL) {
            return -vela__rt__files_done(vela__rt__files_why(error));
        }
    }
    long size = fseek(file, 0, SEEK_END) == 0 ? ftell(file) : -1;
    if (slot != NULL) {
        fseek(file, at, SEEK_SET);
        vela__rt__file_unpin(slot);
    } else {
        fclose(file);
    }
    if (size < 0) {
        return -vela__rt__files_done(VELA__RT__FILE_FAILED);
    }
    vela__rt__files_done(VELA__RT__FILE_OK);
    return (int64_t)size;
}

static inline int64_t vela__rt__files_rename(vela__rt__text from, vela__rt__text to) {
    char* old = vela__rt__path_of(from);
    char* new_name = vela__rt__path_of(to);
    if (old == NULL || new_name == NULL) {
        free(old);
        free(new_name);
        return vela__rt__files_done(VELA__RT__FILE_NOT_FOUND);
    }
    errno = 0;
    int failed = rename(old, new_name);
    int error = errno;
    free(old);
    free(new_name);
    return vela__rt__files_done(failed == 0 ? VELA__RT__FILE_OK : vela__rt__files_why(error));
}

static inline int64_t vela__rt__files_remove(vela__rt__text path) {
    char* name = vela__rt__path_of(path);
    if (name == NULL) {
        return vela__rt__files_done(VELA__RT__FILE_NOT_FOUND);
    }
    errno = 0;
    int failed = remove(name);
    int error = errno;
    free(name);
    return vela__rt__files_done(failed == 0 ? VELA__RT__FILE_OK : vela__rt__files_why(error));
}
#endif

/* Invoke closers before freeing chunks because closer records live inside the arena. */
static inline void vela__rt__region_free(vela__rt__region* r) {
    if (r->fixed_cap > 0) {
        return;
    }
    for (vela__rt__closer* closer = r->closers; closer != NULL; closer = closer->next) {
        if (closer->close_fn != NULL) {
            closer->close_fn(closer->handle);
        }
#if VELA_RT_NEED_FILES
        else {
            int64_t saved_status = vela__rt__file_last_status;
            vela__rt__files_close(closer->handle);
            vela__rt__file_last_status = saved_status;
        }
#endif
    }
    r->closers = NULL;
    vela__rt__chunk* chunk = r->newest;
    while (chunk != NULL) {
        vela__rt__chunk* previous = chunk->previous;
        vela__rt__chunk_free(chunk);
        chunk = previous;
    }
    r->newest = NULL;
#if VELA_RT_NEED_SAFEBLOCKS
    if (r->lock != NULL) {
        vela__rt__safelock_destroy(r->lock);
        r->lock = NULL;
    }
#endif
    if (r->alloc_lock != NULL) {
        pthread_mutex_destroy(r->alloc_lock);
        free(r->alloc_lock);
        r->alloc_lock = NULL;
    }
}

/* Splices worker region chunks and closers into dst, or frees src when dst is NULL. */
static inline void vela__rt__region_splice(vela__rt__region* dst, vela__rt__region* src) {
    if (src == NULL) {
        return;
    }
    if (dst == NULL) {
        vela__rt__region_free(src);
        return;
    }
    vela__rt__region_alloc_lock(dst);
    if (src->newest != NULL) {
        vela__rt__chunk* tail = src->newest;
        while (tail->previous != NULL) {
            tail = tail->previous;
        }
        tail->previous = dst->newest;
        dst->newest = src->newest;
        src->newest = NULL;
    }
    if (src->closers != NULL) {
        vela__rt__closer* tail = src->closers;
        while (tail->next != NULL) {
            tail = tail->next;
        }
        tail->next = dst->closers;
        dst->closers = src->closers;
        src->closers = NULL;
    }
    if (src->refs != NULL) {
        vela__rt__region_ref* tail = src->refs;
        for (;;) {
            *tail->slot = dst;
            if (tail->next == NULL) {
                break;
            }
            tail = tail->next;
        }
        if (dst->spliceable) {
            tail->next = dst->refs;
            dst->refs = src->refs;
        }
        src->refs = NULL;
    }
    vela__rt__region_alloc_unlock(dst);
}

/* Unreachable sentinel silencing missing-return warnings in non-void C functions. */
VELA__RT__MAYBE_UNUSED VELA__RT__COLD static _Noreturn void vela__rt__missing_send(const char* task) {
    fflush(stdout);
    fprintf(stderr, "vela: task '%s' finished without sending a value\n", task);
    abort();
}

#if VELA_RT_NEED_INT512
/* Held as 8 64-bit unsigned limbs in two's complement, least significant first. */

typedef struct vela__rt__int512 {
    uint64_t limbs[8];
} vela__rt__int512;

#if defined(__SIZEOF_INT128__)
__extension__ typedef unsigned __int128 vela__rt__u128;
#endif

#define vela__rt__int512_cast_in(b) \
    __extension__ ({ \
        vela__rt__int512 __cin; \
        memcpy(&__cin, &(b), sizeof(__cin)); \
        __cin; \
    })
#define vela__rt__int512_cast_out(expr) \
    __extension__ ({ \
        vela__rt__int512 __val = (expr); \
        vela_std__1__int512__0__Int512 __ret; \
        memcpy(&__ret, &__val, sizeof(__ret)); \
        __ret; \
    })

static inline bool vela__rt__int512_is_neg(vela__rt__int512 a) {
    return (a.limbs[7] & 0x8000000000000000ULL) != 0;
}

static inline bool vela__rt__int512_is_zero(vela__rt__int512 a) {
    for (int i = 0; i < 8; i++) {
        if (a.limbs[i] != 0) return false;
    }
    return true;
}

static inline bool vela__rt__int512_is_min(vela__rt__int512 a) {
    if (a.limbs[7] != 0x8000000000000000ULL) return false;
    for (int i = 0; i < 7; i++) {
        if (a.limbs[i] != 0) return false;
    }
    return true;
}

static inline int64_t vela__rt__int512_cmp_impl(vela__rt__int512 a, vela__rt__int512 b) {
    bool aneg = vela__rt__int512_is_neg(a);
    bool bneg = vela__rt__int512_is_neg(b);
    if (aneg != bneg) return aneg ? -1 : 1;
    for (int i = 7; i >= 0; i--) {
        if (a.limbs[i] < b.limbs[i]) return -1;
        if (a.limbs[i] > b.limbs[i]) return 1;
    }
    return 0;
}

static inline int vela__rt__u512_cmp(vela__rt__int512 a, vela__rt__int512 b) {
    for (int i = 7; i >= 0; i--) {
        if (a.limbs[i] < b.limbs[i]) return -1;
        if (a.limbs[i] > b.limbs[i]) return 1;
    }
    return 0;
}

static inline bool vela__rt__u512_add(vela__rt__int512 a, vela__rt__int512 b, vela__rt__int512* out) {
    uint64_t carry = 0;
    for (int i = 0; i < 8; i++) {
#if defined(__SIZEOF_INT128__) && !defined(VELA__RT__PORTABLE_ARITHMETIC)
        vela__rt__u128 sum = (vela__rt__u128)a.limbs[i] + b.limbs[i] + carry;
        out->limbs[i] = (uint64_t)sum;
        carry = (uint64_t)(sum >> 64);
#else
        uint64_t ai = a.limbs[i], bi = b.limbs[i];
        uint64_t s1 = ai + carry;
        uint64_t c1 = (s1 < ai) ? 1 : 0;
        uint64_t s2 = s1 + bi;
        uint64_t c2 = (s2 < s1) ? 1 : 0;
        out->limbs[i] = s2;
        carry = c1 + c2;
#endif
    }
    return carry != 0;
}

static inline bool vela__rt__u512_sub(vela__rt__int512 a, vela__rt__int512 b, vela__rt__int512* out) {
    uint64_t borrow = 0;
    for (int i = 0; i < 8; i++) {
#if defined(__SIZEOF_INT128__) && !defined(VELA__RT__PORTABLE_ARITHMETIC)
        vela__rt__u128 ai = a.limbs[i];
        vela__rt__u128 sub = (vela__rt__u128)b.limbs[i] + borrow;
        out->limbs[i] = (uint64_t)(ai - sub);
        borrow = (ai < sub) ? 1 : 0;
#else
        uint64_t ai = a.limbs[i], bi = b.limbs[i];
        uint64_t d1 = ai - borrow;
        uint64_t b1 = (ai < borrow) ? 1 : 0;
        uint64_t d2 = d1 - bi;
        uint64_t b2 = (d1 < bi) ? 1 : 0;
        out->limbs[i] = d2;
        borrow = b1 + b2;
#endif
    }
    return borrow != 0;
}

static inline vela__rt__int512 vela__rt__u512_neg(vela__rt__int512 a) {
    vela__rt__int512 zero = {{0}};
    vela__rt__int512 res;
    vela__rt__u512_sub(zero, a, &res);
    return res;
}

// The low 512 bits of an unsigned product, with no overflow check: text
// parsing bounds its values first (see `vela__rt__int512_of_text`), where a
// checked multiply would trap on the sign bit of a value still in range.
static inline void vela__rt__u512_mul(vela__rt__int512 a, vela__rt__int512 b, vela__rt__int512* out) {
    uint64_t prod[16] = {0};
    for (int i = 0; i < 8; i++) {
        if (a.limbs[i] == 0) continue;
        uint64_t carry = 0;
        for (int j = 0; j < 8; j++) {
#if defined(__SIZEOF_INT128__) && !defined(VELA__RT__PORTABLE_ARITHMETIC)
            vela__rt__u128 cur = (vela__rt__u128)a.limbs[i] * b.limbs[j] + prod[i + j] + carry;
            prod[i + j] = (uint64_t)cur;
            carry = (uint64_t)(cur >> 64);
#else
            uint64_t u_lo = a.limbs[i] & 0xFFFFFFFFULL, u_hi = a.limbs[i] >> 32;
            uint64_t v_lo = b.limbs[j] & 0xFFFFFFFFULL, v_hi = b.limbs[j] >> 32;
            uint64_t p0 = u_lo * v_lo;
            uint64_t p1 = u_lo * v_hi;
            uint64_t p2 = u_hi * v_lo;
            uint64_t p3 = u_hi * v_hi;
            uint64_t lo_sum = (prod[i + j] & 0xFFFFFFFFULL) + (p0 & 0xFFFFFFFFULL) + (carry & 0xFFFFFFFFULL);
            uint64_t mid_sum = (lo_sum >> 32) + (prod[i + j] >> 32) + (p0 >> 32) + (p1 & 0xFFFFFFFFULL) + (p2 & 0xFFFFFFFFULL) + (carry >> 32);
            uint64_t hi_sum = (mid_sum >> 32) + (p1 >> 32) + (p2 >> 32) + p3;
            prod[i + j] = (lo_sum & 0xFFFFFFFFULL) | (mid_sum << 32);
            carry = hi_sum;
#endif
        }
        prod[i + 8] += carry;
    }
    for (int i = 0; i < 8; i++) out->limbs[i] = prod[i];
}

static inline vela__rt__int512 vela__rt__int512_add_impl(vela__rt__int512 a, vela__rt__int512 b) {
    vela__rt__int512 c;
    vela__rt__u512_add(a, b, &c);
    bool ov = (~(a.limbs[7] ^ b.limbs[7]) & (a.limbs[7] ^ c.limbs[7]) & 0x8000000000000000ULL) != 0;
    if (ov) {
        vela__rt__int_trap("integer overflow", "Int512.plus");
    }
    return c;
}

static inline vela__rt__int512 vela__rt__int512_sub_impl(vela__rt__int512 a, vela__rt__int512 b) {
    vela__rt__int512 c;
    vela__rt__u512_sub(a, b, &c);
    bool ov = ((a.limbs[7] ^ b.limbs[7]) & (a.limbs[7] ^ c.limbs[7]) & 0x8000000000000000ULL) != 0;
    if (ov) {
        vela__rt__int_trap("integer overflow", "Int512.minus");
    }
    return c;
}

static inline vela__rt__int512 vela__rt__int512_neg_impl(vela__rt__int512 a) {
    if (vela__rt__int512_is_min(a)) {
        vela__rt__int_trap("integer overflow", "Int512.neg");
    }
    return vela__rt__u512_neg(a);
}

static inline vela__rt__int512 vela__rt__int512_abs_impl(vela__rt__int512 a) {
    if (vela__rt__int512_is_min(a)) {
        vela__rt__int_trap("integer overflow", "Int512.abs");
    }
    return vela__rt__int512_is_neg(a) ? vela__rt__u512_neg(a) : a;
}

static inline vela__rt__int512 vela__rt__int512_mul_impl(vela__rt__int512 a, vela__rt__int512 b) {
    if (vela__rt__int512_is_zero(a) || vela__rt__int512_is_zero(b)) {
        vela__rt__int512 z = {{0}};
        return z;
    }
    bool amin = vela__rt__int512_is_min(a);
    bool bmin = vela__rt__int512_is_min(b);
    if (amin || bmin) {
        vela__rt__int512 other = amin ? b : a;
        if (other.limbs[0] == 1) {
            bool all_zero = true;
            for (int i = 1; i < 8; i++) if (other.limbs[i] != 0) all_zero = false;
            if (all_zero) {
                vela__rt__int512 m = {{0}};
                m.limbs[7] = 0x8000000000000000ULL;
                return m;
            }
        }
        vela__rt__int_trap("integer overflow", "Int512.times");
    }

    bool aneg = vela__rt__int512_is_neg(a);
    bool bneg = vela__rt__int512_is_neg(b);
    bool res_neg = aneg ^ bneg;

    vela__rt__int512 ua = aneg ? vela__rt__u512_neg(a) : a;
    vela__rt__int512 ub = bneg ? vela__rt__u512_neg(b) : b;

    uint64_t prod[16] = {0};
    for (int i = 0; i < 8; i++) {
        if (ua.limbs[i] == 0) continue;
        uint64_t carry = 0;
        for (int j = 0; j < 8; j++) {
#if defined(__SIZEOF_INT128__) && !defined(VELA__RT__PORTABLE_ARITHMETIC)
            vela__rt__u128 cur = (vela__rt__u128)ua.limbs[i] * ub.limbs[j] + prod[i + j] + carry;
            prod[i + j] = (uint64_t)cur;
            carry = (uint64_t)(cur >> 64);
#else
            uint64_t u_lo = ua.limbs[i] & 0xFFFFFFFFULL, u_hi = ua.limbs[i] >> 32;
            uint64_t v_lo = ub.limbs[j] & 0xFFFFFFFFULL, v_hi = ub.limbs[j] >> 32;
            uint64_t p0 = u_lo * v_lo;
            uint64_t p1 = u_lo * v_hi;
            uint64_t p2 = u_hi * v_lo;
            uint64_t p3 = u_hi * v_hi;
            uint64_t lo_sum = (prod[i + j] & 0xFFFFFFFFULL) + (p0 & 0xFFFFFFFFULL) + (carry & 0xFFFFFFFFULL);
            uint64_t mid_sum = (lo_sum >> 32) + (prod[i + j] >> 32) + (p0 >> 32) + (p1 & 0xFFFFFFFFULL) + (p2 & 0xFFFFFFFFULL) + (carry >> 32);
            uint64_t hi_sum = (mid_sum >> 32) + (p1 >> 32) + (p2 >> 32) + p3;
            prod[i + j] = (lo_sum & 0xFFFFFFFFULL) | (mid_sum << 32);
            carry = hi_sum;
#endif
        }
        prod[i + 8] += carry;
    }

    bool ov = false;
    for (int i = 8; i < 16; i++) {
        if (prod[i] != 0) { ov = true; break; }
    }
    vela__rt__int512 res;
    for (int i = 0; i < 8; i++) res.limbs[i] = prod[i];

    if (!ov) {
        if (!res_neg) {
            if ((res.limbs[7] & 0x8000000000000000ULL) != 0) ov = true;
        } else {
            if (vela__rt__int512_is_min(res)) {
                ov = false;
            } else if ((res.limbs[7] & 0x8000000000000000ULL) != 0) {
                ov = true;
            }
        }
    }

    if (ov) {
        vela__rt__int_trap("integer overflow", "Int512.times");
    }
    if (res_neg) res = vela__rt__u512_neg(res);
    return res;
}

static inline void vela__rt__u512_divrem(vela__rt__int512 u, vela__rt__int512 v, vela__rt__int512* q, vela__rt__int512* r) {
    vela__rt__int512 zero = {{0}};
    if (vela__rt__u512_cmp(u, v) < 0) {
        if (q) *q = zero;
        if (r) *r = u;
        return;
    }
    bool v_single = true;
    for (int i = 1; i < 8; i++) {
        if (v.limbs[i] != 0) { v_single = false; break; }
    }
    if (v_single) {
        uint64_t rem = 0;
        uint64_t div = v.limbs[0];
        vela__rt__int512 quot = {{0}};
        for (int i = 7; i >= 0; i--) {
#if defined(__SIZEOF_INT128__) && !defined(VELA__RT__PORTABLE_ARITHMETIC)
            vela__rt__u128 cur = ((vela__rt__u128)rem << 64) | u.limbs[i];
            quot.limbs[i] = (uint64_t)(cur / div);
            rem = (uint64_t)(cur % div);
#else
            // Without 128-bit integers, divide the 96-bit (rem, limb) by div
            // 32 quotient bits at a time: rem << 32 alone would lose bits when
            // div is large, so the running remainder is shifted in single bits.
            uint64_t hi = u.limbs[i] >> 32;
            uint64_t lo = u.limbs[i] & 0xFFFFFFFFULL;
            uint64_t q1 = 0;
            for (int k = 31; k >= 0; k--) {
                uint64_t top = rem >> 63;
                rem = (rem << 1) | ((hi >> k) & 1);
                if (top || rem >= div) {
                    rem -= div;
                    q1 |= 1ULL << k;
                }
            }
            uint64_t q2 = 0;
            for (int k = 31; k >= 0; k--) {
                uint64_t top = rem >> 63;
                rem = (rem << 1) | ((lo >> k) & 1);
                if (top || rem >= div) {
                    rem -= div;
                    q2 |= 1ULL << k;
                }
            }
            quot.limbs[i] = (q1 << 32) | q2;
#endif
        }
        if (q) *q = quot;
        if (r) {
            vela__rt__int512 rem_val = {{0}};
            rem_val.limbs[0] = rem;
            *r = rem_val;
        }
        return;
    }

    int u_bits = 0;
    for (int i = 7; i >= 0; i--) {
        if (u.limbs[i] != 0) {
            u_bits = i * 64 + (64 - __builtin_clzll(u.limbs[i]));
            break;
        }
    }
    vela__rt__int512 quot = {{0}};
    vela__rt__int512 rem = {{0}};
    for (int bit = u_bits - 1; bit >= 0; bit--) {
        uint64_t c = 0;
        for (int i = 0; i < 8; i++) {
            uint64_t next_c = rem.limbs[i] >> 63;
            rem.limbs[i] = (rem.limbs[i] << 1) | c;
            c = next_c;
        }
        int limb_idx = bit / 64;
        int bit_idx = bit % 64;
        if ((u.limbs[limb_idx] >> bit_idx) & 1) {
            rem.limbs[0] |= 1;
        }
        if (vela__rt__u512_cmp(rem, v) >= 0) {
            vela__rt__u512_sub(rem, v, &rem);
            quot.limbs[limb_idx] |= (1ULL << bit_idx);
        }
    }
    if (q) *q = quot;
    if (r) *r = rem;
}

static inline vela__rt__int512 vela__rt__int512_div_impl(vela__rt__int512 a, vela__rt__int512 b) {
    if (vela__rt__int512_is_zero(b)) {
        vela__rt__int_trap("division by zero", "Int512.div");
    }
    if (vela__rt__int512_is_min(a)) {
        bool b_neg1 = true;
        for (int i = 0; i < 8; i++) {
            if (b.limbs[i] != 0xFFFFFFFFFFFFFFFFULL) { b_neg1 = false; break; }
        }
        if (b_neg1) {
            vela__rt__int_trap("integer overflow", "Int512.div");
        }
    }

    bool aneg = vela__rt__int512_is_neg(a);
    bool bneg = vela__rt__int512_is_neg(b);
    bool res_neg = aneg ^ bneg;

    vela__rt__int512 ua = aneg ? vela__rt__u512_neg(a) : a;
    vela__rt__int512 ub = bneg ? vela__rt__u512_neg(b) : b;

    vela__rt__int512 q;
    vela__rt__u512_divrem(ua, ub, &q, NULL);
    if (res_neg) q = vela__rt__u512_neg(q);
    return q;
}

static inline vela__rt__int512 vela__rt__int512_rem_impl(vela__rt__int512 a, vela__rt__int512 b) {
    if (vela__rt__int512_is_zero(b)) {
        vela__rt__int_trap("remainder of division by zero", "Int512.rem");
    }
    bool aneg = vela__rt__int512_is_neg(a);
    bool bneg = vela__rt__int512_is_neg(b);

    vela__rt__int512 ua = aneg ? vela__rt__u512_neg(a) : a;
    vela__rt__int512 ub = bneg ? vela__rt__u512_neg(b) : b;

    vela__rt__int512 r;
    vela__rt__u512_divrem(ua, ub, NULL, &r);
    if (aneg) r = vela__rt__u512_neg(r);
    return r;
}

static inline int64_t vela__rt__int512_to_int64_impl(vela__rt__int512 a) {
    bool neg = vela__rt__int512_is_neg(a);
    if (!neg) {
        for (int i = 1; i < 8; i++) {
            if (a.limbs[i] != 0) vela__rt__int_trap("integer overflow", "Int512.to_int64");
        }
        if (a.limbs[0] > (uint64_t)INT64_MAX) {
            vela__rt__int_trap("integer overflow", "Int512.to_int64");
        }
        return (int64_t)a.limbs[0];
    } else {
        for (int i = 1; i < 8; i++) {
            if (a.limbs[i] != ~0ULL) vela__rt__int_trap("integer overflow", "Int512.to_int64");
        }
        if (a.limbs[0] < (uint64_t)INT64_MIN) {
            vela__rt__int_trap("integer overflow", "Int512.to_int64");
        }
        return (int64_t)a.limbs[0];
    }
}

static inline uint64_t vela__rt__int512_to_uint64_impl(vela__rt__int512 a) {
    if (vela__rt__int512_is_neg(a)) {
        vela__rt__int_trap("integer overflow", "Int512.to_uint64");
    }
    for (int i = 1; i < 8; i++) {
        if (a.limbs[i] != 0) vela__rt__int_trap("integer overflow", "Int512.to_uint64");
    }
    return a.limbs[0];
}

static inline vela__rt__int512 vela__rt__int512_from_int64_impl(int64_t n) {
    vela__rt__int512 r = {{0}};
    r.limbs[0] = (uint64_t)n;
    if (n < 0) {
        for (int i = 1; i < 8; i++) r.limbs[i] = ~0ULL;
    }
    return r;
}

static inline vela__rt__int512 vela__rt__int512_from_uint64_impl(uint64_t n) {
    vela__rt__int512 r = {{0}};
    r.limbs[0] = n;
    return r;
}

static inline vela__rt__int512 vela__rt__int512_of_uint64(uint64_t v) {
    vela__rt__int512 r = {{0}};
    r.limbs[0] = v;
    return r;
}

static inline int vela__rt__int512_of_text(const char* bytes, size_t len, vela__rt__int512* out) {
    size_t i = 0;
    bool negative = false;
    if (len > 0 && bytes[0] == '-') {
        negative = true;
        i = 1;
    } else if (len > 0 && bytes[0] == '+') {
        i = 1;
    }
    if (i >= len) {
        return 1;
    }
    uint64_t base = 10u;
    if (len - i > 2 && bytes[i] == '0') {
        switch (bytes[i + 1]) {
        case 'x': case 'X': base = 16u; break;
        case 'o': case 'O': base = 8u; break;
        case 'b': case 'B': base = 2u; break;
        default: break;
        }
        if (base != 10u) {
            i += 2;
        }
    }
    if (i >= len) {
        return 1;
    }

    vela__rt__int512 limit = {{0}};
    if (negative) {
        limit.limbs[7] = 0x8000000000000000ULL;
    } else {
        for (int k = 0; k < 7; k++) limit.limbs[k] = ~0ULL;
        limit.limbs[7] = 0x7FFFFFFFFFFFFFFFULL;
    }

    vela__rt__int512 mag = {{0}};
    vela__rt__int512 vbase = vela__rt__int512_of_uint64(base);

    for (; i < len; i++) {
        unsigned char c = (unsigned char)bytes[i];
        uint64_t digit = base;
        if (c >= '0' && c <= '9') {
            digit = (uint64_t)(c - '0');
        } else if (c >= 'a' && c <= 'f') {
            digit = (uint64_t)(c - 'a') + 10u;
        } else if (c >= 'A' && c <= 'F') {
            digit = (uint64_t)(c - 'A') + 10u;
        }
        if (digit >= base) {
            return 1;
        }
        vela__rt__int512 vdigit = vela__rt__int512_of_uint64(digit);
        vela__rt__int512 max_prev;
        vela__rt__u512_sub(limit, vdigit, &max_prev);
        vela__rt__int512 max_mag;
        vela__rt__u512_divrem(max_prev, vbase, &max_mag, NULL);
        if (vela__rt__u512_cmp(mag, max_mag) > 0) {
            return 2;
        }
        vela__rt__u512_mul(mag, vbase, &mag);
        vela__rt__u512_add(mag, vdigit, &mag);
    }

    if (negative) {
        *out = vela__rt__u512_neg(mag);
    } else {
        *out = mag;
    }
    return 0;
}

static inline size_t vela__rt__int512_to_str(vela__rt__int512 a, char* buf) {
    if (vela__rt__int512_is_zero(a)) {
        buf[0] = '0';
        buf[1] = '\0';
        return 1;
    }
    bool neg = vela__rt__int512_is_neg(a);
    vela__rt__int512 mag;
    if (neg) {
        mag = vela__rt__u512_neg(a);
    } else {
        mag = a;
    }

    char tmp[200];
    int pos = 0;
    vela__rt__int512 ten19 = vela__rt__int512_of_uint64(10000000000000000000ULL);

    while (!vela__rt__int512_is_zero(mag)) {
        vela__rt__int512 q, r;
        vela__rt__u512_divrem(mag, ten19, &q, &r);
        uint64_t chunk = r.limbs[0];
        mag = q;

        if (vela__rt__int512_is_zero(mag)) {
            while (chunk > 0) {
                tmp[pos++] = (char)('0' + (chunk % 10));
                chunk /= 10;
            }
        } else {
            for (int k = 0; k < 19; k++) {
                tmp[pos++] = (char)('0' + (chunk % 10));
                chunk /= 10;
            }
        }
    }
    if (neg) {
        tmp[pos++] = '-';
    }

    for (int k = 0; k < pos; k++) {
        buf[k] = tmp[pos - 1 - k];
    }
    buf[pos] = '\0';
    return (size_t)pos;
}

static inline int64_t vela__rt__int512_parse_status_impl(vela__rt__text t) {
    vela__rt__int512 val;
    int status = vela__rt__int512_of_text(t.bytes, (size_t)(t.len < 0 ? 0 : t.len), &val);
    return (int64_t)status;
}

static inline vela__rt__int512 vela__rt__int512_parse_value_impl(vela__rt__text t) {
    vela__rt__int512 val = {{0}};
    vela__rt__int512_of_text(t.bytes, (size_t)(t.len < 0 ? 0 : t.len), &val);
    return val;
}

static inline vela__rt__text vela__rt__int512_to_text_impl(vela__rt__int512 a, vela__rt__region* r) {
    char buf[200];
    size_t len = vela__rt__int512_to_str(a, buf);
    return vela__rt__text_in(r, buf, len);
}

#define vela__rt__int512_add(a, b) vela__rt__int512_cast_out(vela__rt__int512_add_impl(vela__rt__int512_cast_in(a), vela__rt__int512_cast_in(b)))
#define vela__rt__int512_sub(a, b) vela__rt__int512_cast_out(vela__rt__int512_sub_impl(vela__rt__int512_cast_in(a), vela__rt__int512_cast_in(b)))
#define vela__rt__int512_mul(a, b) vela__rt__int512_cast_out(vela__rt__int512_mul_impl(vela__rt__int512_cast_in(a), vela__rt__int512_cast_in(b)))
#define vela__rt__int512_div(a, b) vela__rt__int512_cast_out(vela__rt__int512_div_impl(vela__rt__int512_cast_in(a), vela__rt__int512_cast_in(b)))
#define vela__rt__int512_rem(a, b) vela__rt__int512_cast_out(vela__rt__int512_rem_impl(vela__rt__int512_cast_in(a), vela__rt__int512_cast_in(b)))
#define vela__rt__int512_neg(a) vela__rt__int512_cast_out(vela__rt__int512_neg_impl(vela__rt__int512_cast_in(a)))
#define vela__rt__int512_abs(a) vela__rt__int512_cast_out(vela__rt__int512_abs_impl(vela__rt__int512_cast_in(a)))
#define vela__rt__int512_cmp(a, b) vela__rt__int512_cmp_impl(vela__rt__int512_cast_in(a), vela__rt__int512_cast_in(b))
#define vela__rt__int512_to_int64(a) vela__rt__int512_to_int64_impl(vela__rt__int512_cast_in(a))
#define vela__rt__int512_to_uint64(a) vela__rt__int512_to_uint64_impl(vela__rt__int512_cast_in(a))
#define vela__rt__int512_from_int64(n) vela__rt__int512_cast_out(vela__rt__int512_from_int64_impl(n))
#define vela__rt__int512_from_uint64(n) vela__rt__int512_cast_out(vela__rt__int512_from_uint64_impl(n))
#define vela__rt__int512_parse_status(t) vela__rt__int512_parse_status_impl(t)
#define vela__rt__int512_parse_value(t) vela__rt__int512_cast_out(vela__rt__int512_parse_value_impl(t))
#define vela__rt__int512_to_text(a, into) vela__rt__int512_to_text_impl(vela__rt__int512_cast_in(a), (into))
#endif

#if VELA_RT_NEED_SOCKETS
/* Socket runtime for std/web non-blocking networking. */

enum {
    VELA__RT__SOCK_OK = 0,
    VELA__RT__SOCK_WOULD_BLOCK = 1,
    VELA__RT__SOCK_CLOSED = 2,
    VELA__RT__SOCK_FAILED = 3,
    VELA__RT__SOCK_INVALID_HANDLE = 4,
    VELA__RT__SOCK_ADDR_IN_USE = 5,
    VELA__RT__SOCK_CONN_REFUSED = 6,
    VELA__RT__SOCK_CONN_RESET = 7,
    VELA__RT__SOCK_TIMEOUT = 8
};

/* A socket's slot. Besides the descriptor, it keeps bytes read but not yet used (the stash) and bytes queued
   but not yet sent (the queue, live from out_start to out_len), both outside any region and freed on close,
   so a server holding many connections for long keeps only what each one still needs.
   Slots live in a static page directory with a free list and atomic pin counts (matching the channel table),
   so hot-path lookups avoid the global table mutex and concurrent closes wait for in-flight operations. */
#define VELA__RT__SOCK_PAGE_SLOTS 256u
#define VELA__RT__SOCK_PAGE_COUNT 4096u
#define VELA__RT__SOCK_SLOT_COUNT ((size_t)VELA__RT__SOCK_PAGE_SLOTS * (size_t)VELA__RT__SOCK_PAGE_COUNT)
/* Pack [31-bit generation | 1-bit destroying | 32-bit pins] into one atomic word to eliminate close ABA. */
#define VELA__RT__SOCK_SLOT_GEN_SHIFT 33u
#define VELA__RT__SOCK_SLOT_DESTROYING (UINT64_C(1) << 32)
#define VELA__RT__SOCK_SLOT_PIN_MASK UINT64_C(0xffffffff)

typedef struct vela__rt__socket_slot {
    _Atomic int fd;
    _Atomic uint64_t state;
    size_t next_free;
    char* in_bytes;
    size_t in_len, in_cap;
    char* out_bytes;
    size_t out_start, out_len, out_cap;
} vela__rt__socket_slot;

typedef struct vela__rt__socket_table {
    size_t next_page;
    size_t free_head;
    pthread_mutex_t lock;
} vela__rt__socket_table;

static _Atomic(vela__rt__socket_slot*) vela__rt__global_socket_pages[VELA__RT__SOCK_PAGE_COUNT];
static _Thread_local int64_t vela__rt__sock_last_status = VELA__RT__SOCK_OK;

static inline vela__rt__socket_table* vela__rt__sockets(void) {
    static vela__rt__socket_table table = { 0, (size_t)-1, PTHREAD_MUTEX_INITIALIZER };
    return &table;
}

static inline uint32_t vela__rt__socket_next_gen(uint32_t gen) {
    /* Keep generations in 1..0x7fffffff so signed int64_t handles stay strictly positive. */
    gen++;
    if (gen == 0 || gen > 0x7fffffffu) {
        return 1u;
    }
    return gen;
}

static inline vela__rt__socket_slot* vela__rt__socket_slot_at(size_t index) {
    if (index >= VELA__RT__SOCK_SLOT_COUNT) {
        return NULL;
    }
    vela__rt__socket_slot* page = atomic_load_explicit(
        &vela__rt__global_socket_pages[index / VELA__RT__SOCK_PAGE_SLOTS],
        memory_order_acquire
    );
    if (page == NULL) {
        return NULL;
    }
    return &page[index % VELA__RT__SOCK_PAGE_SLOTS];
}

/* Per-thread one-slot free cache so accept/close on worker threads avoid the global socket mutex.
   A single 1-word cell is registered with pthread_setspecific once per thread so hot paths never call it. */
static _Thread_local size_t* vela__rt__sock_free_cell = NULL;
static pthread_once_t vela__rt__sock_tls_once = PTHREAD_ONCE_INIT;
static pthread_key_t vela__rt__sock_tls_key;
static _Atomic bool vela__rt__sock_tls_ready = false;

static inline void vela__rt__sock_tls_destructor(void* ptr) {
    vela__rt__sock_free_cell = NULL;
    size_t* cell = (size_t*)ptr;
    if (cell == NULL) {
        return;
    }
    size_t raw = *cell;
    free(cell);
    if (raw == 0u) {
        return;
    }
    size_t index = raw - 1u;
    vela__rt__socket_slot* slot = vela__rt__socket_slot_at(index);
    if (slot == NULL) {
        return;
    }
    vela__rt__socket_table* table = vela__rt__sockets();
    pthread_mutex_lock(&table->lock);
    slot->next_free = table->free_head;
    table->free_head = index;
    pthread_mutex_unlock(&table->lock);
}

static inline void vela__rt__sock_tls_init(void) {
    if (pthread_key_create(&vela__rt__sock_tls_key, vela__rt__sock_tls_destructor) == 0) {
        atomic_store_explicit(&vela__rt__sock_tls_ready, true, memory_order_release);
    }
}

static inline size_t* vela__rt__sock_tls_cell(void) {
    if (vela__rt__sock_free_cell != NULL) {
        return vela__rt__sock_free_cell;
    }
    if (!atomic_load_explicit(&vela__rt__sock_tls_ready, memory_order_acquire)) {
        pthread_once(&vela__rt__sock_tls_once, vela__rt__sock_tls_init);
        if (!atomic_load_explicit(&vela__rt__sock_tls_ready, memory_order_acquire)) {
            return NULL;
        }
    }
    size_t* cell = (size_t*)malloc(sizeof(size_t));
    if (cell == NULL) {
        return NULL;
    }
    *cell = 0u;
    if (pthread_setspecific(vela__rt__sock_tls_key, cell) != 0) {
        free(cell);
        return NULL;
    }
    vela__rt__sock_free_cell = cell;
    return cell;
}

/* Caller holds table->lock and table->free_head == (size_t)-1. */
static inline void vela__rt__socket_add_page_locked(vela__rt__socket_table* table) {
    if (table->next_page >= VELA__RT__SOCK_PAGE_COUNT) {
        pthread_mutex_unlock(&table->lock);
        vela__rt__out_of_memory();
    }
    size_t page_index = table->next_page;
    vela__rt__socket_slot* page = (vela__rt__socket_slot*)calloc(
        VELA__RT__SOCK_PAGE_SLOTS, sizeof(vela__rt__socket_slot)
    );
    if (page == NULL) {
        pthread_mutex_unlock(&table->lock);
        vela__rt__out_of_memory();
    }
    size_t base = page_index * VELA__RT__SOCK_PAGE_SLOTS;
    for (size_t i = 0; i < VELA__RT__SOCK_PAGE_SLOTS; i++) {
        atomic_init(&page[i].fd, -1);
        atomic_init(&page[i].state, VELA__RT__SOCK_SLOT_DESTROYING);
        page[i].next_free = i + 1 < VELA__RT__SOCK_PAGE_SLOTS ? base + i + 1 : table->free_head;
    }
    table->free_head = base;
    atomic_store_explicit(&vela__rt__global_socket_pages[page_index], page, memory_order_release);
    table->next_page++;
}

static inline int64_t vela__rt__web_socket_status(void) {
    return vela__rt__sock_last_status;
}

static inline int64_t vela__rt__sockets_done(int64_t status) {
    vela__rt__sock_last_status = status;
    return status;
}

static inline vela__rt__socket_slot* vela__rt__socket_pin(int64_t handle) {
    if (handle <= 0) {
        return NULL;
    }
    uint64_t raw = (uint64_t)handle;
    size_t index = (size_t)(uint32_t)raw;
    uint32_t generation = (uint32_t)(raw >> 32);
    if (generation == 0u || generation > 0x7fffffffu) {
        return NULL;
    }
    vela__rt__socket_slot* slot = vela__rt__socket_slot_at(index);
    if (slot == NULL) {
        return NULL;
    }
    uint64_t s = atomic_load_explicit(&slot->state, memory_order_acquire);
    for (;;) {
        if ((uint32_t)(s >> VELA__RT__SOCK_SLOT_GEN_SHIFT) != generation ||
            (s & VELA__RT__SOCK_SLOT_DESTROYING) != 0u ||
            (s & VELA__RT__SOCK_SLOT_PIN_MASK) == VELA__RT__SOCK_SLOT_PIN_MASK) {
            return NULL;
        }
        if (atomic_compare_exchange_weak_explicit(
                &slot->state, &s, s + 1u,
                memory_order_acq_rel, memory_order_acquire)) {
            break;
        }
    }
    return slot;
}

static inline void vela__rt__socket_unpin(vela__rt__socket_slot* slot) {
    atomic_fetch_sub_explicit(&slot->state, 1u, memory_order_release);
}

static inline bool vela__rt__socket_set_nonblocking(int fd) {
    int flags = fcntl(fd, F_GETFL, 0);
    if (flags < 0) {
        return false;
    }
    return fcntl(fd, F_SETFL, flags | O_NONBLOCK) >= 0;
}

static inline int64_t vela__rt__web_socket_close(int64_t handle) {
    if (handle <= 0) {
        return vela__rt__sockets_done(VELA__RT__SOCK_INVALID_HANDLE);
    }
    uint64_t raw = (uint64_t)handle;
    size_t index = (size_t)(uint32_t)raw;
    uint32_t generation = (uint32_t)(raw >> 32);
    if (generation == 0u || generation > 0x7fffffffu) {
        return vela__rt__sockets_done(VELA__RT__SOCK_INVALID_HANDLE);
    }
    vela__rt__socket_slot* slot = vela__rt__socket_slot_at(index);
    if (slot == NULL) {
        return vela__rt__sockets_done(VELA__RT__SOCK_INVALID_HANDLE);
    }
    /* Claim exclusive destruction atomically with generation check so concurrent closes cannot ABA or double-close. */
    uint64_t s = atomic_load_explicit(&slot->state, memory_order_acquire);
    for (;;) {
        if ((uint32_t)(s >> VELA__RT__SOCK_SLOT_GEN_SHIFT) != generation ||
            (s & VELA__RT__SOCK_SLOT_DESTROYING) != 0u) {
            return vela__rt__sockets_done(VELA__RT__SOCK_INVALID_HANDLE);
        }
        if (atomic_compare_exchange_weak_explicit(
                &slot->state, &s, s | VELA__RT__SOCK_SLOT_DESTROYING,
                memory_order_acq_rel, memory_order_acquire)) {
            break;
        }
    }
    /* Wait for any in-flight operations holding a pin to leave the slot. */
    while ((atomic_load_explicit(&slot->state, memory_order_acquire) & VELA__RT__SOCK_SLOT_PIN_MASK) != 0u) {
        sched_yield();
    }
    int fd = atomic_load_explicit(&slot->fd, memory_order_relaxed);
    atomic_store_explicit(&slot->fd, -1, memory_order_relaxed);
    free(slot->in_bytes);
    free(slot->out_bytes);
    slot->in_bytes = NULL;
    slot->out_bytes = NULL;
    slot->in_len = slot->in_cap = 0;
    slot->out_start = slot->out_len = slot->out_cap = 0;
    atomic_store_explicit(
        &slot->state,
        ((uint64_t)generation << VELA__RT__SOCK_SLOT_GEN_SHIFT) | VELA__RT__SOCK_SLOT_DESTROYING,
        memory_order_release
    );

    size_t* cell = vela__rt__sock_tls_cell();
    if (cell != NULL && *cell == 0u) {
        *cell = index + 1u;
    } else {
        vela__rt__socket_table* table = vela__rt__sockets();
        pthread_mutex_lock(&table->lock);
        slot->next_free = table->free_head;
        table->free_head = index;
        pthread_mutex_unlock(&table->lock);
    }

    int res = close(fd);
    return vela__rt__sockets_done(res == 0 ? VELA__RT__SOCK_OK : VELA__RT__SOCK_FAILED);
}

static inline void vela__rt__web_socket_closer_hook(int64_t handle) {
    int64_t saved_status = vela__rt__sock_last_status;
    vela__rt__web_socket_close(handle);
    vela__rt__sock_last_status = saved_status;
}

static inline int64_t vela__rt__socket_alloc_slot(int fd, vela__rt__region* within) {
    size_t index;
    vela__rt__socket_slot* slot;
    size_t* cell = vela__rt__sock_free_cell;
    if (cell != NULL && *cell != 0u) {
        index = *cell - 1u;
        *cell = 0u;
        slot = vela__rt__socket_slot_at(index);
    } else {
        vela__rt__socket_table* table = vela__rt__sockets();
        pthread_mutex_lock(&table->lock);
        if (table->free_head == (size_t)-1) {
            vela__rt__socket_add_page_locked(table);
        }
        index = table->free_head;
        slot = vela__rt__socket_slot_at(index);
        table->free_head = slot->next_free;
        pthread_mutex_unlock(&table->lock);
    }

    uint64_t prev_state = atomic_load_explicit(&slot->state, memory_order_relaxed);
    uint32_t gen = vela__rt__socket_next_gen((uint32_t)(prev_state >> VELA__RT__SOCK_SLOT_GEN_SHIFT));
    slot->in_bytes = NULL;
    slot->in_len = slot->in_cap = 0;
    slot->out_bytes = NULL;
    slot->out_start = slot->out_len = slot->out_cap = 0;
    atomic_store_explicit(&slot->fd, fd, memory_order_relaxed);
    atomic_store_explicit(&slot->state, (uint64_t)gen << VELA__RT__SOCK_SLOT_GEN_SHIFT, memory_order_release);
    int64_t handle = (int64_t)(((uint64_t)gen << 32) | (uint64_t)index);
    if (within != NULL) {
        vela__rt__region_add_closer(within, handle, vela__rt__web_socket_closer_hook);
    }
    vela__rt__sockets_done(VELA__RT__SOCK_OK);
    return handle;
}

static inline int64_t vela__rt__web_socket_open(vela__rt__region* within) {
#if defined(SOCK_NONBLOCK) && defined(SOCK_CLOEXEC)
    int fd = socket(AF_INET, SOCK_STREAM | SOCK_NONBLOCK | SOCK_CLOEXEC, 0);
    if (fd < 0) {
        return -vela__rt__sockets_done(VELA__RT__SOCK_FAILED);
    }
    int yes = 1;
    setsockopt(fd, SOL_SOCKET, SO_REUSEADDR, (const void*)&yes, sizeof(yes));
#ifdef SO_NOSIGPIPE
    setsockopt(fd, SOL_SOCKET, SO_NOSIGPIPE, (const void*)&yes, sizeof(yes));
#endif
    return vela__rt__socket_alloc_slot(fd, within);
#else
    int fd = socket(AF_INET, SOCK_STREAM, 0);
    if (fd < 0) {
        return -vela__rt__sockets_done(VELA__RT__SOCK_FAILED);
    }
    int yes = 1;
    setsockopt(fd, SOL_SOCKET, SO_REUSEADDR, (const void*)&yes, sizeof(yes));
#ifdef SO_NOSIGPIPE
    setsockopt(fd, SOL_SOCKET, SO_NOSIGPIPE, (const void*)&yes, sizeof(yes));
#endif
    if (!vela__rt__socket_set_nonblocking(fd)) {
        close(fd);
        return -vela__rt__sockets_done(VELA__RT__SOCK_FAILED);
    }
    return vela__rt__socket_alloc_slot(fd, within);
#endif
}

static inline int64_t vela__rt__web_socket_open_owned(void) {
    return vela__rt__web_socket_open(NULL);
}

static inline bool vela__rt__web_socket_set_reuseport(int64_t handle) {
    vela__rt__socket_slot* slot = vela__rt__socket_pin(handle);
    if (slot == NULL) {
        return false;
    }
    bool ok = false;
#ifdef SO_REUSEPORT
    int fd = atomic_load_explicit(&slot->fd, memory_order_relaxed);
    int yes = 1;
    ok = setsockopt(fd, SOL_SOCKET, SO_REUSEPORT, (const void*)&yes, sizeof(yes)) == 0;
#endif
    vela__rt__socket_unpin(slot);
    return ok;
}

static inline int64_t vela__rt__web_socket_bind(int64_t handle, vela__rt__text host, int64_t port) {
    vela__rt__socket_slot* slot = vela__rt__socket_pin(handle);
    if (slot == NULL) {
        return -vela__rt__sockets_done(VELA__RT__SOCK_INVALID_HANDLE);
    }
    int fd = atomic_load_explicit(&slot->fd, memory_order_relaxed);
    struct sockaddr_in addr;
    memset(&addr, 0, sizeof(addr));
    addr.sin_family = AF_INET;
    addr.sin_port = htons((uint16_t)port);

    char host_buf[64];
    size_t host_len = (size_t)(host.len < 0 ? 0 : host.len);
    if (host_len >= sizeof(host_buf)) {
        vela__rt__socket_unpin(slot);
        return -vela__rt__sockets_done(VELA__RT__SOCK_FAILED);
    }
    if (host_len == 0 || (host_len == 7 && memcmp(host.bytes, "0.0.0.0", 7) == 0)) {
        addr.sin_addr.s_addr = htonl(INADDR_ANY);
    } else if (host_len == 9 && memcmp(host.bytes, "127.0.0.1", 9) == 0) {
        addr.sin_addr.s_addr = htonl(INADDR_LOOPBACK);
    } else {
        memcpy(host_buf, host.bytes, host_len);
        host_buf[host_len] = '\0';
        if (inet_pton(AF_INET, host_buf, &addr.sin_addr) <= 0) {
            vela__rt__socket_unpin(slot);
            return -vela__rt__sockets_done(VELA__RT__SOCK_FAILED);
        }
    }

    int res = bind(fd, (struct sockaddr*)&addr, sizeof(addr));
    int err = res != 0 ? errno : 0;
    vela__rt__socket_unpin(slot);
    if (res != 0) {
        if (err == EADDRINUSE) {
            return -vela__rt__sockets_done(VELA__RT__SOCK_ADDR_IN_USE);
        }
        return -vela__rt__sockets_done(VELA__RT__SOCK_FAILED);
    }
    return vela__rt__sockets_done(VELA__RT__SOCK_OK);
}

static inline bool vela__rt__web_socket_set_accept_timeout(int64_t handle, int64_t timeout_ms) {
#if defined(__linux__) && defined(SOCK_NONBLOCK) && defined(SOCK_CLOEXEC)
    if (timeout_ms <= 0) {
        return false;
    }
    vela__rt__socket_slot* slot = vela__rt__socket_pin(handle);
    if (slot == NULL) {
        return false;
    }
    int fd = atomic_load_explicit(&slot->fd, memory_order_relaxed);
    int flags = fcntl(fd, F_GETFL, 0);
    bool ok = false;
    struct timeval tv;
    tv.tv_sec = (time_t)(timeout_ms / 1000);
    tv.tv_usec = (suseconds_t)((timeout_ms % 1000) * 1000);
    /* Set SO_RCVTIMEO before clearing O_NONBLOCK so a setsockopt failure never leaves accept blocking forever. */
    if (flags >= 0 && setsockopt(fd, SOL_SOCKET, SO_RCVTIMEO, (const void*)&tv, sizeof(tv)) == 0) {
        ok = fcntl(fd, F_SETFL, flags & ~O_NONBLOCK) == 0;
    }
    vela__rt__socket_unpin(slot);
    return ok;
#else
    (void)handle;
    (void)timeout_ms;
    return false;
#endif
}

static inline int64_t vela__rt__web_socket_listen(int64_t handle, int64_t backlog) {
    vela__rt__socket_slot* slot = vela__rt__socket_pin(handle);
    if (slot == NULL) {
        return -vela__rt__sockets_done(VELA__RT__SOCK_INVALID_HANDLE);
    }
    int fd = atomic_load_explicit(&slot->fd, memory_order_relaxed);
#ifdef __linux__
    /* Accepted Linux sockets inherit TCP_NODELAY from the listener, skipping one setsockopt per request. */
    int yes = 1;
    setsockopt(fd, IPPROTO_TCP, TCP_NODELAY, (const void*)&yes, sizeof(yes));
#endif
    int res = listen(fd, backlog > 0 ? (int)backlog : 128);
    vela__rt__socket_unpin(slot);
    if (res != 0) {
        return -vela__rt__sockets_done(VELA__RT__SOCK_FAILED);
    }
    return vela__rt__sockets_done(VELA__RT__SOCK_OK);
}

static inline int64_t vela__rt__web_socket_accept(int64_t handle, vela__rt__region* within) {
    vela__rt__socket_slot* slot = vela__rt__socket_pin(handle);
    if (slot == NULL) {
        return -vela__rt__sockets_done(VELA__RT__SOCK_INVALID_HANDLE);
    }
    int fd = atomic_load_explicit(&slot->fd, memory_order_relaxed);
    struct sockaddr_in client_addr;
    socklen_t client_len = sizeof(client_addr);
#if defined(__linux__) && defined(SOCK_NONBLOCK) && defined(SOCK_CLOEXEC)
    int client_fd = accept4(fd, (struct sockaddr*)&client_addr, &client_len, SOCK_NONBLOCK | SOCK_CLOEXEC);
#else
    int client_fd = accept(fd, (struct sockaddr*)&client_addr, &client_len);
#endif
    int err = client_fd < 0 ? errno : 0;
    vela__rt__socket_unpin(slot);
    if (client_fd < 0) {
        if (err == EAGAIN || err == EWOULDBLOCK || err == EINTR || err == ECONNABORTED) {
            return -vela__rt__sockets_done(VELA__RT__SOCK_WOULD_BLOCK);
        }
        return -vela__rt__sockets_done(VELA__RT__SOCK_FAILED);
    }
#if !(defined(__linux__) && defined(SOCK_NONBLOCK) && defined(SOCK_CLOEXEC))
    vela__rt__socket_set_nonblocking(client_fd);
#endif
#if !defined(__linux__) || defined(SO_NOSIGPIPE)
    int yes = 1;
#endif
#ifndef __linux__
    setsockopt(client_fd, IPPROTO_TCP, TCP_NODELAY, (const void*)&yes, sizeof(yes));
#endif
#ifdef SO_NOSIGPIPE
    setsockopt(client_fd, SOL_SOCKET, SO_NOSIGPIPE, (const void*)&yes, sizeof(yes));
#endif
    return vela__rt__socket_alloc_slot(client_fd, within);
}

static inline int64_t vela__rt__web_socket_connect(int64_t handle, vela__rt__text host, int64_t port) {
    vela__rt__socket_slot* slot = vela__rt__socket_pin(handle);
    if (slot == NULL) {
        return -vela__rt__sockets_done(VELA__RT__SOCK_INVALID_HANDLE);
    }
    int fd = atomic_load_explicit(&slot->fd, memory_order_relaxed);
    struct sockaddr_in addr;
    memset(&addr, 0, sizeof(addr));
    addr.sin_family = AF_INET;
    addr.sin_port = htons((uint16_t)port);

    char host_buf[64];
    size_t host_len = (size_t)(host.len < 0 ? 0 : host.len);
    if (host_len >= sizeof(host_buf)) {
        vela__rt__socket_unpin(slot);
        return -vela__rt__sockets_done(VELA__RT__SOCK_FAILED);
    }
    if (host_len == 0 || (host_len == 9 && memcmp(host.bytes, "127.0.0.1", 9) == 0)) {
        addr.sin_addr.s_addr = htonl(INADDR_LOOPBACK);
    } else {
        memcpy(host_buf, host.bytes, host_len);
        host_buf[host_len] = '\0';
        if (inet_pton(AF_INET, host_buf, &addr.sin_addr) <= 0) {
            vela__rt__socket_unpin(slot);
            return -vela__rt__sockets_done(VELA__RT__SOCK_FAILED);
        }
    }

    int res = connect(fd, (struct sockaddr*)&addr, sizeof(addr));
    int err = res != 0 ? errno : 0;
    vela__rt__socket_unpin(slot);
    if (res == 0) {
        return vela__rt__sockets_done(VELA__RT__SOCK_OK);
    }
    if (err == EINPROGRESS || err == EWOULDBLOCK) {
        return vela__rt__sockets_done(VELA__RT__SOCK_WOULD_BLOCK);
    }
    if (err == ECONNREFUSED) {
        return -vela__rt__sockets_done(VELA__RT__SOCK_CONN_REFUSED);
    }
    return -vela__rt__sockets_done(VELA__RT__SOCK_FAILED);
}

#ifndef MSG_NOSIGNAL
#define MSG_NOSIGNAL 0
#endif

static inline int64_t vela__rt__web_socket_write(int64_t handle, vela__rt__text data) {
    vela__rt__socket_slot* slot = vela__rt__socket_pin(handle);
    if (slot == NULL) {
        return -vela__rt__sockets_done(VELA__RT__SOCK_INVALID_HANDLE);
    }
    if (data.len <= 0) {
        vela__rt__socket_unpin(slot);
        return vela__rt__sockets_done(VELA__RT__SOCK_OK);
    }
    int fd = atomic_load_explicit(&slot->fd, memory_order_relaxed);
    ssize_t n;
    do {
        n = send(fd, data.bytes, (size_t)data.len, MSG_NOSIGNAL);
    } while (n < 0 && errno == EINTR);
    int err = n < 0 ? errno : 0;
    vela__rt__socket_unpin(slot);
    if (n < 0) {
        if (err == EAGAIN || err == EWOULDBLOCK) {
            vela__rt__sockets_done(VELA__RT__SOCK_WOULD_BLOCK);
            return 0;
        }
        if (err == EPIPE || err == ECONNRESET) {
            return -vela__rt__sockets_done(VELA__RT__SOCK_CONN_RESET);
        }
        return -vela__rt__sockets_done(VELA__RT__SOCK_FAILED);
    }
    vela__rt__sockets_done(VELA__RT__SOCK_OK);
    return (int64_t)n;
}

/* Appends n bytes to a growing buffer, doubling it as needed. */
static inline void vela__rt__socket_buf_add(char** bytes, size_t* len, size_t* cap, const char* src, size_t n) {
    if (n == 0) {
        return;
    }
    if (n > SIZE_MAX - *len) {
        vela__rt__out_of_memory();
    }
    if (*len + n > *cap) {
        size_t want = *cap == 0 ? 4096 : *cap;
        while (want < *len + n) {
            if (want > SIZE_MAX / 2) {
                want = *len + n;
                break;
            }
            want *= 2;
        }
        char* grown = realloc(*bytes, want);
        if (grown == NULL) {
            vela__rt__out_of_memory();
        }
        *bytes = grown;
        *cap = want;
    }
    memcpy(*bytes + *len, src, n);
    *len += n;
}

/* Keeps data in the socket's stash; gives how many bytes the stash holds, or -1 for a closed socket. */
static inline int64_t vela__rt__web_socket_stash(int64_t handle, vela__rt__text data) {
    vela__rt__socket_slot* slot = vela__rt__socket_pin(handle);
    if (slot == NULL) {
        return -1;
    }
    if (data.len > 0) {
        vela__rt__socket_buf_add(&slot->in_bytes, &slot->in_len, &slot->in_cap, data.bytes, (size_t)data.len);
    }
    int64_t len = (int64_t)slot->in_len;
    vela__rt__socket_unpin(slot);
    return len;
}

/* A copy of the socket's stash in 'into'. */
static inline vela__rt__text vela__rt__web_socket_stashed(int64_t handle, vela__rt__region* into) {
    vela__rt__socket_slot* slot = vela__rt__socket_pin(handle);
    if (slot == NULL || slot->in_len == 0) {
        if (slot != NULL) vela__rt__socket_unpin(slot);
        return (vela__rt__text){ "", 0 };
    }
    size_t len = slot->in_len;
    char* copy = vela__rt__region_alloc(into, len, 1);
    memcpy(copy, slot->in_bytes, len);
    vela__rt__socket_unpin(slot);
    return (vela__rt__text){ copy, (int64_t)len };
}

/* Empties the socket's stash and gives back its memory. */
static inline void vela__rt__web_socket_unstash(int64_t handle) {
    vela__rt__socket_slot* slot = vela__rt__socket_pin(handle);
    if (slot == NULL) {
        return;
    }
    free(slot->in_bytes);
    slot->in_bytes = NULL;
    slot->in_len = slot->in_cap = 0;
    vela__rt__socket_unpin(slot);
}

/* Consumes count bytes from the front of the socket's stash. */
static inline void vela__rt__web_socket_stash_consume(int64_t handle, int64_t count) {
    vela__rt__socket_slot* slot = vela__rt__socket_pin(handle);
    if (slot == NULL || count <= 0) {
        if (slot != NULL) vela__rt__socket_unpin(slot);
        return;
    }
    if ((size_t)count >= slot->in_len) {
        free(slot->in_bytes);
        slot->in_bytes = NULL;
        slot->in_len = slot->in_cap = 0;
    } else {
        memmove(slot->in_bytes, slot->in_bytes + count, slot->in_len - (size_t)count);
        slot->in_len -= (size_t)count;
    }
    vela__rt__socket_unpin(slot);
}

static inline int64_t vela__rt__socket_flush_pinned(vela__rt__socket_slot* slot) {
    int fd = atomic_load_explicit(&slot->fd, memory_order_relaxed);
    while (slot->out_start < slot->out_len) {
        ssize_t n = send(fd, slot->out_bytes + slot->out_start, slot->out_len - slot->out_start, MSG_NOSIGNAL);
        if (n < 0) {
            if (errno == EINTR) {
                continue;
            }
            if (errno == EAGAIN || errno == EWOULDBLOCK) {
                break;
            }
            return -vela__rt__sockets_done(errno == EPIPE || errno == ECONNRESET ? VELA__RT__SOCK_CONN_RESET : VELA__RT__SOCK_FAILED);
        }
        slot->out_start += (size_t)n;
    }
    if (slot->out_start == slot->out_len) {
        free(slot->out_bytes);
        slot->out_bytes = NULL;
        slot->out_start = slot->out_len = slot->out_cap = 0;
    }
    vela__rt__sockets_done(VELA__RT__SOCK_OK);
    return (int64_t)(slot->out_len - slot->out_start);
}

/* Sends what the socket takes now from its queue. Gives the bytes still queued, or a negative status when the
   connection is gone; the queue's memory is given back once it is empty. */
static inline int64_t vela__rt__web_socket_flush(int64_t handle) {
    vela__rt__socket_slot* slot = vela__rt__socket_pin(handle);
    if (slot == NULL) {
        return -vela__rt__sockets_done(VELA__RT__SOCK_INVALID_HANDLE);
    }
    int64_t left = vela__rt__socket_flush_pinned(slot);
    vela__rt__socket_unpin(slot);
    return left;
}

/* Sends (head, body) directly with sendmsg/iovec when nothing is queued, eliminating heap allocation and body
   copies on the common fast path. Any unsent tail is copied into the socket queue for non-blocking drain. */
static inline int64_t vela__rt__web_socket_queue_pair(int64_t handle, vela__rt__text head, vela__rt__text body) {
    vela__rt__socket_slot* slot = vela__rt__socket_pin(handle);
    if (slot == NULL) {
        return -vela__rt__sockets_done(VELA__RT__SOCK_INVALID_HANDLE);
    }
    size_t len1 = head.len > 0 ? (size_t)head.len : 0;
    size_t len2 = body.len > 0 ? (size_t)body.len : 0;
    if (len1 == 0 && len2 == 0) {
        int64_t left = (int64_t)(slot->out_len - slot->out_start);
        vela__rt__socket_unpin(slot);
        vela__rt__sockets_done(VELA__RT__SOCK_OK);
        return left;
    }
    if (slot->out_len == slot->out_start) {
        int fd = atomic_load_explicit(&slot->fd, memory_order_relaxed);
        size_t sent = 0;
        size_t total = len1 + len2;
        while (sent < total) {
            ssize_t n;
            if (sent < len1 && len2 > 0) {
                struct iovec iov[2];
                iov[0].iov_base = (void*)(head.bytes + sent);
                iov[0].iov_len = len1 - sent;
                iov[1].iov_base = (void*)body.bytes;
                iov[1].iov_len = len2;
                struct msghdr msg;
                memset(&msg, 0, sizeof(msg));
                msg.msg_iov = iov;
                msg.msg_iovlen = 2;
                n = sendmsg(fd, &msg, MSG_NOSIGNAL);
            } else if (sent < len1) {
                n = send(fd, head.bytes + sent, len1 - sent, MSG_NOSIGNAL);
            } else {
                size_t off2 = sent - len1;
                n = send(fd, body.bytes + off2, len2 - off2, MSG_NOSIGNAL);
            }
            if (n < 0) {
                if (errno == EINTR) {
                    continue;
                }
                if (errno == EAGAIN || errno == EWOULDBLOCK) {
                    break;
                }
                int err = errno;
                vela__rt__socket_unpin(slot);
                return -vela__rt__sockets_done(err == EPIPE || err == ECONNRESET ? VELA__RT__SOCK_CONN_RESET : VELA__RT__SOCK_FAILED);
            }
            if (n == 0) {
                break;
            }
            sent += (size_t)n;
        }
        if (sent == total) {
            vela__rt__socket_unpin(slot);
            vela__rt__sockets_done(VELA__RT__SOCK_OK);
            return 0;
        }
        if (sent < len1) {
            vela__rt__socket_buf_add(&slot->out_bytes, &slot->out_len, &slot->out_cap, head.bytes + sent, len1 - sent);
            if (len2 > 0) {
                vela__rt__socket_buf_add(&slot->out_bytes, &slot->out_len, &slot->out_cap, body.bytes, len2);
            }
        } else {
            size_t off2 = sent - len1;
            vela__rt__socket_buf_add(&slot->out_bytes, &slot->out_len, &slot->out_cap, body.bytes + off2, len2 - off2);
        }
        int64_t left = (int64_t)(slot->out_len - slot->out_start);
        vela__rt__socket_unpin(slot);
        vela__rt__sockets_done(VELA__RT__SOCK_OK);
        return left;
    }
    if (slot->out_start > 0) {
        memmove(slot->out_bytes, slot->out_bytes + slot->out_start, slot->out_len - slot->out_start);
        slot->out_len -= slot->out_start;
        slot->out_start = 0;
    }
    if (len1 > 0) {
        vela__rt__socket_buf_add(&slot->out_bytes, &slot->out_len, &slot->out_cap, head.bytes, len1);
    }
    if (len2 > 0) {
        vela__rt__socket_buf_add(&slot->out_bytes, &slot->out_len, &slot->out_cap, body.bytes, len2);
    }
    int64_t left = vela__rt__socket_flush_pinned(slot);
    vela__rt__socket_unpin(slot);
    return left;
}

/* Queues data to send after what is queued already, and sends what the socket takes now; never waits. Gives
   the bytes still queued, or a negative status when the connection is gone. */
static inline int64_t vela__rt__web_socket_queue(int64_t handle, vela__rt__text data) {
    return vela__rt__web_socket_queue_pair(handle, data, (vela__rt__text){ "", 0 });
}

/* The bytes still queued on the socket; 0 for a closed one. */
static inline int64_t vela__rt__web_socket_queued(int64_t handle) {
    vela__rt__socket_slot* slot = vela__rt__socket_pin(handle);
    if (slot == NULL) {
        return 0;
    }
    int64_t left = (int64_t)(slot->out_len - slot->out_start);
    vela__rt__socket_unpin(slot);
    return left;
}

/* Accepts a connection whose socket no region closes: its owner closes it. */
static inline int64_t vela__rt__web_socket_accept_owned(int64_t handle) {
    return vela__rt__web_socket_accept(handle, NULL);
}

/* Stack-first reads keep small HTTP requests in the 4 KB region bucket and avoid wasting bytes on EAGAIN/EOF. */
#define VELA__RT__SOCK_READ_STACK_MAX 8192u

static inline vela__rt__text vela__rt__web_socket_read(int64_t handle, int64_t max_bytes, vela__rt__region* into) {
    vela__rt__socket_slot* slot = vela__rt__socket_pin(handle);
    if (slot == NULL || max_bytes <= 0) {
        if (slot != NULL) vela__rt__socket_unpin(slot);
        vela__rt__sockets_done(VELA__RT__SOCK_INVALID_HANDLE);
        return (vela__rt__text){ "", 0 };
    }
    size_t cap = (size_t)max_bytes;
    int fd = atomic_load_explicit(&slot->fd, memory_order_relaxed);
    char stack_buf[VELA__RT__SOCK_READ_STACK_MAX];
    bool on_stack = cap <= VELA__RT__SOCK_READ_STACK_MAX;
    char* buf = on_stack ? stack_buf : vela__rt__region_alloc(into, cap, 1);
    ssize_t n;
    do {
        n = recv(fd, buf, cap, 0);
    } while (n < 0 && errno == EINTR);
    int err = n < 0 ? errno : 0;
    vela__rt__socket_unpin(slot);
    if (!on_stack) {
        size_t keep = n > 0 ? (size_t)n : 0u;
        if (keep < cap) {
            vela__rt__region_alloc_lock(into);
            vela__rt__chunk* chunk = into->newest;
            if (chunk != NULL && buf + cap == (char*)chunk->data + chunk->used) {
                chunk->used -= (cap - keep);
            } else if (chunk != NULL && chunk->previous != NULL &&
                       buf + cap == (char*)chunk->previous->data + chunk->previous->used) {
                chunk->previous->used -= (cap - keep);
            }
            vela__rt__region_alloc_unlock(into);
        }
    }
    if (n == 0) {
        vela__rt__sockets_done(VELA__RT__SOCK_CLOSED);
        return (vela__rt__text){ "", 0 };
    }
    if (n < 0) {
        if (err == EAGAIN || err == EWOULDBLOCK) {
            vela__rt__sockets_done(VELA__RT__SOCK_WOULD_BLOCK);
            return (vela__rt__text){ "", 0 };
        }
        if (err == ECONNRESET) {
            vela__rt__sockets_done(VELA__RT__SOCK_CONN_RESET);
            return (vela__rt__text){ "", 0 };
        }
        vela__rt__sockets_done(VELA__RT__SOCK_FAILED);
        return (vela__rt__text){ "", 0 };
    }
    vela__rt__sockets_done(VELA__RT__SOCK_OK);
    return on_stack ? vela__rt__text_in(into, stack_buf, (size_t)n) : (vela__rt__text){ buf, (int64_t)n };
}

static inline int vela__rt__clamp_poll_ms(int64_t ms) {
    if (ms < 0) return -1;
    if (ms > (int64_t)INT_MAX) return INT_MAX;
    return (int)ms;
}

static inline int64_t vela__rt__web_socket_poll(int64_t handle, int64_t events, int64_t timeout_ms) {
    vela__rt__socket_slot* slot = vela__rt__socket_pin(handle);
    if (slot == NULL) {
        return -vela__rt__sockets_done(VELA__RT__SOCK_INVALID_HANDLE);
    }
    struct pollfd pfd;
    pfd.fd = atomic_load_explicit(&slot->fd, memory_order_relaxed);
    pfd.events = 0;
    if (events & 1) pfd.events |= POLLIN;
    if (events & 2) pfd.events |= POLLOUT;
    pfd.revents = 0;

    int res = poll(&pfd, 1, vela__rt__clamp_poll_ms(timeout_ms));
    int err = res < 0 ? errno : 0;
    vela__rt__socket_unpin(slot);
    if (res < 0) {
        if (err == EINTR) {
            return vela__rt__sockets_done(VELA__RT__SOCK_WOULD_BLOCK);
        }
        return -vela__rt__sockets_done(VELA__RT__SOCK_FAILED);
    }
    if (res == 0) {
        return vela__rt__sockets_done(VELA__RT__SOCK_TIMEOUT);
    }
    int64_t ready = 0;
    if (pfd.revents & (POLLIN | POLLHUP | POLLERR)) {
        ready |= 1;
    }
    if (pfd.revents & POLLOUT) {
        ready |= 2;
    }
    vela__rt__sockets_done(VELA__RT__SOCK_OK);
    return ready;
}
#endif

#if VELA_RT_NEED_SOCKETS || VELA_RT_NEED_GUI
static inline int64_t vela__rt__web_time_ms(void) {
    struct timespec ts;
#if defined(CLOCK_MONOTONIC)
    if (clock_gettime(CLOCK_MONOTONIC, &ts) == 0) {
        return (int64_t)ts.tv_sec * 1000 + (int64_t)(ts.tv_nsec / 1000000);
    }
#endif
    clock_gettime(CLOCK_REALTIME, &ts);
    return (int64_t)ts.tv_sec * 1000 + (int64_t)(ts.tv_nsec / 1000000);
}

static inline int64_t vela__rt__web_sleep_ms(int64_t ms) {
    if (ms > 0) {
        poll(NULL, 0, ms > (int64_t)INT_MAX ? INT_MAX : (int)ms);
    }
    return 0;
}
#endif

#if VELA_RT_NEED_SOCKETS
typedef struct vela__rt__poll_entry {
    int64_t handle;
    uint32_t entry_gen;
    int fd;
    int16_t events;
    int16_t revents;
    bool active;
} vela__rt__poll_entry;

#define VELA__RT__POLL_TOMBSTONE ((size_t)1)

typedef struct vela__rt__poll_ready {
    size_t idx;
    uint32_t gen;
} vela__rt__poll_ready;

typedef struct vela__rt__poll_table {
#if VELA_RT_HAVE_EPOLL
    int epfd;
#endif
    vela__rt__poll_entry* entries;
    size_t entry_cap;
    size_t entry_count;
    size_t active_count;
    size_t free_head;
    size_t* hash_slots;
    size_t hash_cap;
    size_t hash_used;
    size_t hash_tombs;
    vela__rt__poll_ready* ready_indices;
    size_t ready_count;
    size_t ready_cap;
#if !VELA_RT_HAVE_EPOLL
    struct pollfd* pfds;
    size_t* pfd_map;
    size_t pfd_cap;
#endif
} vela__rt__poll_table;

static pthread_once_t vela__rt__poll_tls_once = PTHREAD_ONCE_INIT;
static pthread_key_t vela__rt__poll_tls_key;
static _Thread_local vela__rt__poll_table* vela__rt__tls_poll_table = NULL;

static void vela__rt__poll_table_destroy(void* ptr) {
    vela__rt__poll_table* table = (vela__rt__poll_table*)ptr;
    vela__rt__tls_poll_table = NULL;
    if (table == NULL) {
        return;
    }
#if VELA_RT_HAVE_EPOLL
    if (table->epfd >= 0) {
        close(table->epfd);
    }
#else
    free(table->pfds);
    free(table->pfd_map);
#endif
    free(table->entries);
    free(table->hash_slots);
    free(table->ready_indices);
    free(table);
}

static void vela__rt__poll_tls_init(void) {
    (void)pthread_key_create(&vela__rt__poll_tls_key, vela__rt__poll_table_destroy);
}

static inline vela__rt__poll_table* vela__rt__poll_table_get(void) {
    if (vela__rt__tls_poll_table != NULL) {
        return vela__rt__tls_poll_table;
    }
    (void)pthread_once(&vela__rt__poll_tls_once, vela__rt__poll_tls_init);
    vela__rt__poll_table* table = (vela__rt__poll_table*)calloc(1, sizeof(vela__rt__poll_table));
    if (table == NULL) {
        vela__rt__out_of_memory();
    }
#if VELA_RT_HAVE_EPOLL
    table->epfd = -1;
#endif
    table->free_head = (size_t)-1;
    (void)pthread_setspecific(vela__rt__poll_tls_key, table);
    vela__rt__tls_poll_table = table;
    return table;
}

static inline uint64_t vela__rt__poll_hash(int64_t handle) {
    uint64_t x = (uint64_t)handle;
    x = (x ^ (x >> 30)) * UINT64_C(0xbf58476d1ce4e5b9);
    x = (x ^ (x >> 27)) * UINT64_C(0x94d049bb133111eb);
    return x ^ (x >> 31);
}

static inline void vela__rt__poll_hash_rehash(vela__rt__poll_table* table, size_t new_cap) {
    size_t* slots = (size_t*)calloc(new_cap, sizeof(size_t));
    if (slots == NULL) {
        vela__rt__out_of_memory();
    }
    size_t mask = new_cap - 1;
    size_t used = 0;
    for (size_t i = 0; i < table->entry_count; i++) {
        if (!table->entries[i].active) {
            continue;
        }
        size_t pos = (size_t)(vela__rt__poll_hash(table->entries[i].handle) & mask);
        while (slots[pos] != 0) {
            pos = (pos + 1) & mask;
        }
        slots[pos] = i + 2;
        used++;
    }
    free(table->hash_slots);
    table->hash_slots = slots;
    table->hash_cap = new_cap;
    table->hash_used = used;
    table->hash_tombs = 0;
}

static inline size_t vela__rt__poll_hash_find(const vela__rt__poll_table* table, int64_t handle) {
    if (table->hash_cap == 0 || table->active_count == 0) {
        return (size_t)-1;
    }
    size_t mask = table->hash_cap - 1;
    size_t pos = (size_t)(vela__rt__poll_hash(handle) & mask);
    for (;;) {
        size_t val = table->hash_slots[pos];
        if (val == 0) {
            return (size_t)-1;
        }
        if (val != VELA__RT__POLL_TOMBSTONE) {
            size_t idx = val - 2;
            if (table->entries[idx].active && table->entries[idx].handle == handle) {
                return idx;
            }
        }
        pos = (pos + 1) & mask;
    }
}

static inline void vela__rt__poll_hash_insert(vela__rt__poll_table* table, int64_t handle, size_t idx) {
    if (table->hash_cap == 0) {
        vela__rt__poll_hash_rehash(table, 128);
    } else if ((table->hash_used + table->hash_tombs) * 10 >= table->hash_cap * 7) {
        size_t new_cap = table->hash_used * 2 >= table->hash_cap ? table->hash_cap * 2 : table->hash_cap;
        vela__rt__poll_hash_rehash(table, new_cap);
    }
    size_t mask = table->hash_cap - 1;
    size_t pos = (size_t)(vela__rt__poll_hash(handle) & mask);
    size_t first_tomb = (size_t)-1;
    for (;;) {
        size_t val = table->hash_slots[pos];
        if (val == 0) {
            size_t dst = first_tomb != (size_t)-1 ? first_tomb : pos;
            if (first_tomb != (size_t)-1) {
                table->hash_tombs--;
            }
            table->hash_slots[dst] = idx + 2;
            table->hash_used++;
            return;
        }
        if (val == VELA__RT__POLL_TOMBSTONE && first_tomb == (size_t)-1) {
            first_tomb = pos;
        }
        pos = (pos + 1) & mask;
    }
}

static inline void vela__rt__poll_hash_remove(vela__rt__poll_table* table, int64_t handle) {
    if (table->hash_cap == 0) {
        return;
    }
    size_t mask = table->hash_cap - 1;
    size_t pos = (size_t)(vela__rt__poll_hash(handle) & mask);
    for (;;) {
        size_t val = table->hash_slots[pos];
        if (val == 0) {
            return;
        }
        if (val != VELA__RT__POLL_TOMBSTONE) {
            size_t idx = val - 2;
            if (table->entries[idx].active && table->entries[idx].handle == handle) {
                table->hash_slots[pos] = VELA__RT__POLL_TOMBSTONE;
                table->hash_used--;
                table->hash_tombs++;
                return;
            }
        }
        pos = (pos + 1) & mask;
    }
}

static inline void vela__rt__poll_record_ready(vela__rt__poll_table* table, size_t idx) {
    if (table->ready_count == table->ready_cap) {
        size_t new_cap = table->ready_cap == 0 ? 64 : table->ready_cap * 2;
        vela__rt__poll_ready* grown = (vela__rt__poll_ready*)realloc(
            table->ready_indices, new_cap * sizeof(vela__rt__poll_ready)
        );
        if (grown == NULL) {
            vela__rt__out_of_memory();
        }
        table->ready_indices = grown;
        table->ready_cap = new_cap;
    }
    table->ready_indices[table->ready_count].idx = idx;
    table->ready_indices[table->ready_count].gen = table->entries[idx].entry_gen;
    table->ready_count++;
}

static inline void vela__rt__poll_clear_ready(vela__rt__poll_table* table) {
    for (size_t i = 0; i < table->ready_count; i++) {
        vela__rt__poll_ready ref = table->ready_indices[i];
        if (ref.idx < table->entry_count && table->entries[ref.idx].entry_gen == ref.gen) {
            table->entries[ref.idx].revents = 0;
        }
    }
    table->ready_count = 0;
}

#if VELA_RT_HAVE_EPOLL
static inline int vela__rt__poll_ensure_epfd(vela__rt__poll_table* table) {
    if (table->epfd >= 0) {
        return table->epfd;
    }
    int epfd = epoll_create1(EPOLL_CLOEXEC);
    if (epfd >= 0) {
        table->epfd = epfd;
    }
    return epfd;
}

static inline uint32_t vela__rt__poll_to_epoll(int64_t events) {
    uint32_t mask = 0;
    if (events & 1) mask |= EPOLLIN;
    if (events & 2) mask |= EPOLLOUT;
    return mask;
}
#endif

static inline void vela__rt__web_poll_clear(void) {
    vela__rt__poll_table* table = vela__rt__poll_table_get();
#if VELA_RT_HAVE_EPOLL
    if (table->epfd >= 0) {
        if (table->active_count <= 64) {
            for (size_t i = 0; i < table->entry_count; i++) {
                if (table->entries[i].active && table->entries[i].fd >= 0) {
                    (void)epoll_ctl(table->epfd, EPOLL_CTL_DEL, table->entries[i].fd, NULL);
                }
            }
        } else {
            close(table->epfd);
            table->epfd = -1;
        }
    }
#endif
    table->entry_count = 0;
    table->active_count = 0;
    table->free_head = (size_t)-1;
    table->ready_count = 0;
    if (table->hash_slots != NULL && table->hash_cap > 0) {
        memset(table->hash_slots, 0, table->hash_cap * sizeof(size_t));
    }
    table->hash_used = 0;
    table->hash_tombs = 0;
}

static inline int64_t vela__rt__web_poll_add(int64_t handle, int64_t events) {
    vela__rt__poll_table* table = vela__rt__poll_table_get();
    vela__rt__socket_slot* slot = vela__rt__socket_pin(handle);
    if (slot == NULL) {
        return -1;
    }
    int fd = atomic_load_explicit(&slot->fd, memory_order_relaxed);
    vela__rt__socket_unpin(slot);
#if VELA_RT_HAVE_EPOLL
    int epfd = vela__rt__poll_ensure_epfd(table);
    if (epfd < 0) {
        return -1;
    }
#endif
    size_t existing = vela__rt__poll_hash_find(table, handle);
    if (existing != (size_t)-1) {
        vela__rt__poll_entry* entry = &table->entries[existing];
        entry->events = (int16_t)events;
        entry->revents = 0;
#if VELA_RT_HAVE_EPOLL
        struct epoll_event ev;
        ev.events = vela__rt__poll_to_epoll(events);
        ev.data.u64 = ((uint64_t)entry->entry_gen << 32) | (uint64_t)existing;
        if (entry->fd != fd) {
            if (entry->fd >= 0) {
                (void)epoll_ctl(epfd, EPOLL_CTL_DEL, entry->fd, NULL);
            }
            entry->fd = fd;
            if (epoll_ctl(epfd, EPOLL_CTL_ADD, fd, &ev) != 0 && errno == EEXIST) {
                (void)epoll_ctl(epfd, EPOLL_CTL_MOD, fd, &ev);
            }
        } else {
            if (epoll_ctl(epfd, EPOLL_CTL_MOD, fd, &ev) != 0 && errno == ENOENT) {
                (void)epoll_ctl(epfd, EPOLL_CTL_ADD, fd, &ev);
            }
        }
#else
        entry->fd = fd;
#endif
        return 0;
    }
    size_t idx;
    if (table->free_head != (size_t)-1) {
        idx = table->free_head;
        table->free_head = (size_t)table->entries[idx].handle;
    } else {
        if (table->entry_count == table->entry_cap) {
            size_t new_cap = table->entry_cap == 0 ? 64 : table->entry_cap * 2;
            vela__rt__poll_entry* grown = (vela__rt__poll_entry*)realloc(
                table->entries, new_cap * sizeof(vela__rt__poll_entry)
            );
            if (grown == NULL) {
                vela__rt__out_of_memory();
            }
            for (size_t i = table->entry_cap; i < new_cap; i++) {
                grown[i].handle = 0;
                grown[i].entry_gen = 0;
                grown[i].fd = -1;
                grown[i].events = 0;
                grown[i].revents = 0;
                grown[i].active = false;
            }
            table->entries = grown;
            table->entry_cap = new_cap;
        }
        idx = table->entry_count++;
    }
    vela__rt__poll_entry* entry = &table->entries[idx];
    entry->entry_gen++;
    entry->handle = handle;
    entry->fd = fd;
    entry->events = (int16_t)events;
    entry->revents = 0;
    entry->active = true;
#if VELA_RT_HAVE_EPOLL
    struct epoll_event ev;
    ev.events = vela__rt__poll_to_epoll(events);
    ev.data.u64 = ((uint64_t)entry->entry_gen << 32) | (uint64_t)idx;
    if (epoll_ctl(epfd, EPOLL_CTL_ADD, fd, &ev) != 0) {
        if (errno == EEXIST) {
            if (epoll_ctl(epfd, EPOLL_CTL_MOD, fd, &ev) != 0) {
                entry->active = false;
                entry->handle = (int64_t)table->free_head;
                table->free_head = idx;
                return -1;
            }
        } else {
            entry->active = false;
            entry->handle = (int64_t)table->free_head;
            table->free_head = idx;
            return -1;
        }
    }
#endif
    table->active_count++;
    vela__rt__poll_hash_insert(table, handle, idx);
    return 0;
}

static inline int64_t vela__rt__web_poll_remove(int64_t handle) {
    vela__rt__poll_table* table = vela__rt__poll_table_get();
    size_t idx = vela__rt__poll_hash_find(table, handle);
    if (idx == (size_t)-1) {
        return -1;
    }
    vela__rt__poll_entry* entry = &table->entries[idx];
#if VELA_RT_HAVE_EPOLL
    if (table->epfd >= 0 && entry->fd >= 0) {
        (void)epoll_ctl(table->epfd, EPOLL_CTL_DEL, entry->fd, NULL);
    }
#endif
    vela__rt__poll_hash_remove(table, handle);
    entry->active = false;
    entry->fd = -1;
    entry->revents = 0;
    entry->entry_gen++;
    entry->handle = (int64_t)table->free_head;
    table->free_head = idx;
    table->active_count--;
    return 0;
}

static inline int64_t vela__rt__web_poll_wait(int64_t timeout_ms) {
    vela__rt__poll_table* table = vela__rt__poll_table_get();
    vela__rt__poll_clear_ready(table);
    int wait_ms = vela__rt__clamp_poll_ms(timeout_ms);
    if (table->active_count == 0) {
        if (wait_ms > 0) {
            poll(NULL, 0, wait_ms);
        }
        return 0;
    }
#if VELA_RT_HAVE_EPOLL
    if (table->epfd < 0) {
        if (wait_ms > 0) {
            poll(NULL, 0, wait_ms);
        }
        return 0;
    }
    struct epoll_event evs[256];
    int res = epoll_wait(table->epfd, evs, 256, wait_ms);
    if (res <= 0) {
        return res < 0 && errno != EINTR ? -1 : 0;
    }
    int64_t ready_count = 0;
    for (int j = 0; j < res; j++) {
        uint64_t packed = evs[j].data.u64;
        size_t idx = (size_t)(uint32_t)packed;
        uint32_t gen = (uint32_t)(packed >> 32);
        if (idx >= table->entry_count) {
            continue;
        }
        vela__rt__poll_entry* entry = &table->entries[idx];
        if (!entry->active || entry->entry_gen != gen) {
            continue;
        }
        int64_t rev = 0;
        if (evs[j].events & (EPOLLIN | EPOLLHUP | EPOLLERR)) rev |= 1;
        if (evs[j].events & EPOLLOUT) rev |= 2;
        if (rev != 0) {
            entry->revents = (int16_t)rev;
            vela__rt__poll_record_ready(table, idx);
            ready_count++;
        }
    }
    return ready_count;
#else
    if (table->entry_count > table->pfd_cap) {
        size_t new_cap = table->pfd_cap == 0 ? 64 : table->pfd_cap;
        while (new_cap < table->entry_count) {
            new_cap *= 2;
        }
        struct pollfd* new_pfds = (struct pollfd*)realloc(table->pfds, new_cap * sizeof(struct pollfd));
        size_t* new_map = (size_t*)realloc(table->pfd_map, new_cap * sizeof(size_t));
        if (new_pfds == NULL || new_map == NULL) {
            free(new_pfds);
            free(new_map);
            vela__rt__out_of_memory();
        }
        table->pfds = new_pfds;
        table->pfd_map = new_map;
        table->pfd_cap = new_cap;
    }
    size_t valid = 0;
    for (size_t i = 0; i < table->entry_count; i++) {
        if (!table->entries[i].active) {
            continue;
        }
        vela__rt__socket_slot* slot = vela__rt__socket_pin(table->entries[i].handle);
        if (slot != NULL) {
            int fd = atomic_load_explicit(&slot->fd, memory_order_relaxed);
            vela__rt__socket_unpin(slot);
            if (fd >= 0) {
                table->pfds[valid].fd = fd;
                table->pfds[valid].events = 0;
                if (table->entries[i].events & 1) table->pfds[valid].events |= POLLIN;
                if (table->entries[i].events & 2) table->pfds[valid].events |= POLLOUT;
                table->pfds[valid].revents = 0;
                table->pfd_map[valid] = i;
                valid++;
            }
        }
    }
    if (valid == 0) {
        if (wait_ms > 0) {
            poll(NULL, 0, wait_ms);
        }
        return 0;
    }
    int res = poll(table->pfds, (nfds_t)valid, wait_ms);
    if (res <= 0) {
        return res < 0 && errno != EINTR ? -1 : 0;
    }
    int64_t ready_count = 0;
    for (size_t j = 0; j < valid; j++) {
        int64_t rev = 0;
        if (table->pfds[j].revents & (POLLIN | POLLHUP | POLLERR)) rev |= 1;
        if (table->pfds[j].revents & POLLOUT) rev |= 2;
        if (rev != 0) {
            size_t idx = table->pfd_map[j];
            table->entries[idx].revents = (int16_t)rev;
            vela__rt__poll_record_ready(table, idx);
            ready_count++;
        }
    }
    return ready_count;
#endif
}

static inline int64_t vela__rt__web_poll_revents(int64_t handle) {
    vela__rt__poll_table* table = vela__rt__poll_table_get();
    size_t idx = vela__rt__poll_hash_find(table, handle);
    return idx == (size_t)-1 ? 0 : (int64_t)table->entries[idx].revents;
}

static inline bool vela__rt__web_poll_is_readable(int64_t handle) {
    vela__rt__poll_table* table = vela__rt__poll_table_get();
    size_t idx = vela__rt__poll_hash_find(table, handle);
    return idx != (size_t)-1 && (table->entries[idx].revents & 1) != 0;
}

static inline bool vela__rt__web_poll_is_writable(int64_t handle) {
    vela__rt__poll_table* table = vela__rt__poll_table_get();
    size_t idx = vela__rt__poll_hash_find(table, handle);
    return idx != (size_t)-1 && (table->entries[idx].revents & 2) != 0;
}

static inline int64_t vela__rt__web_poll_ready_count(void) {
    vela__rt__poll_table* table = vela__rt__poll_table_get();
    return (int64_t)table->ready_count;
}

static inline int64_t vela__rt__web_poll_ready_at(int64_t index) {
    vela__rt__poll_table* table = vela__rt__poll_table_get();
    if (index < 0 || (size_t)index >= table->ready_count) {
        return -1;
    }
    vela__rt__poll_ready ref = table->ready_indices[(size_t)index];
    if (ref.idx >= table->entry_count || !table->entries[ref.idx].active || table->entries[ref.idx].entry_gen != ref.gen) {
        return -1;
    }
    return table->entries[ref.idx].handle;
}

static inline int64_t vela__rt__web_poll_ready_revents_at(int64_t index) {
    vela__rt__poll_table* table = vela__rt__poll_table_get();
    if (index < 0 || (size_t)index >= table->ready_count) {
        return 0;
    }
    vela__rt__poll_ready ref = table->ready_indices[(size_t)index];
    if (ref.idx >= table->entry_count || !table->entries[ref.idx].active || table->entries[ref.idx].entry_gen != ref.gen) {
        return 0;
    }
    return (int64_t)table->entries[ref.idx].revents;
}
#endif

#if VELA_RT_NEED_TEXT_EXTRA || VELA_RT_NEED_SOCKETS
static inline int64_t vela__rt__web_text_find(vela__rt__text haystack, vela__rt__text needle, int64_t from) {
    if (from < 0 || from > haystack.len || needle.len < 0) {
        return -1;
    }
    if (needle.len == 0) {
        return from;
    }
    if (haystack.len - from < needle.len) {
        return -1;
    }
    const char* start = haystack.bytes + from;
    size_t remaining = (size_t)(haystack.len - from - needle.len + 1);
    unsigned char first = (unsigned char)needle.bytes[0];
    while (remaining > 0) {
        const char* hit = (const char*)memchr(start, first, remaining);
        if (hit == NULL) {
            return -1;
        }
        if (needle.len == 1 || memcmp(hit, needle.bytes, (size_t)needle.len) == 0) {
            return (int64_t)(hit - haystack.bytes);
        }
        size_t step = (size_t)(hit - start) + 1;
        start += step;
        remaining -= step;
    }
    return -1;
}

static inline bool vela__rt__web_text_is_lower(vela__rt__text s) {
    for (int64_t i = 0; i < s.len; i++) {
        char c = s.bytes[i];
        if (c >= 'A' && c <= 'Z') {
            return false;
        }
    }
    return true;
}

static inline bool vela__rt__web_text_has_crlf(vela__rt__text s) {
    for (int64_t i = 0; i < s.len; i++) {
        char c = s.bytes[i];
        if (c == '\r' || c == '\n') {
            return true;
        }
    }
    return false;
}

static inline bool vela__rt__web_ascii_eq_ci(const char* a, const char* b, int64_t len) {
    for (int64_t i = 0; i < len; i++) {
        unsigned char ca = (unsigned char)a[i];
        unsigned char cb = (unsigned char)b[i];
        if (ca >= 'A' && ca <= 'Z') ca = (unsigned char)(ca + ('a' - 'A'));
        if (cb >= 'A' && cb <= 'Z') cb = (unsigned char)(cb + ('a' - 'A'));
        if (ca != cb) return false;
    }
    return true;
}

static inline bool vela__rt__web_ascii_contains_ci(const char* hay, int64_t hay_len, const char* needle, int64_t needle_len) {
    if (needle_len <= 0 || hay_len < needle_len) {
        return false;
    }
    for (int64_t i = 0; i + needle_len <= hay_len; i++) {
        if (vela__rt__web_ascii_eq_ci(hay + i, needle, needle_len)) {
            return true;
        }
    }
    return false;
}

static inline bool vela__rt__web_is_tchar(uint8_t c) {
    if ((c >= 'a' && c <= 'z') || (c >= 'A' && c <= 'Z') || (c >= '0' && c <= '9')) {
        return true;
    }
    switch (c) {
    case '!': case '#': case '$': case '%': case '&': case '\'': case '*':
    case '+': case '-': case '.': case '^': case '_': case '`': case '|': case '~':
        return true;
    default:
        return false;
    }
}

/* Single-pass header scan over [0, hdr_end):
 * returns -1 (no body framing header), -2 (Transfer-Encoding ending in chunked),
 * >= 0 (parsed Content-Length), or -3 (invalid/conflicting; let parse_request report 400). */
static inline int64_t vela__rt__web_http_head_meta(vela__rt__text raw, int64_t hdr_end) {
    if (hdr_end <= 0 || hdr_end > raw.len) {
        return -1;
    }
    int64_t pos = 0;
    /* Skip the request line, rejecting bare CR/LF. */
    while (pos + 1 < hdr_end && !(raw.bytes[pos] == '\r' && raw.bytes[pos + 1] == '\n')) {
        if (raw.bytes[pos] == '\r' || raw.bytes[pos] == '\n') {
            return -3;
        }
        pos++;
    }
    if (pos + 2 > hdr_end) {
        return -1;
    }
    pos += 2;
    bool has_cl = false;
    bool has_te = false;
    bool te_chunked_final = false;
    bool te_chunked_seen = false;
    int64_t cl_val = -1;
    while (pos < hdr_end) {
        int64_t line_end = pos;
        while (line_end < hdr_end && !(line_end + 1 < hdr_end && raw.bytes[line_end] == '\r' && raw.bytes[line_end + 1] == '\n')) {
            if (raw.bytes[line_end] == '\r' || raw.bytes[line_end] == '\n') {
                return -3;
            }
            line_end++;
        }
        int64_t colon = pos;
        while (colon < line_end && raw.bytes[colon] != ':') {
            if (!vela__rt__web_is_tchar((uint8_t)raw.bytes[colon])) {
                return -3;
            }
            colon++;
        }
        if (colon == pos || colon >= line_end) {
            return -3;
        }
        int64_t name_len = colon - pos;
        if (name_len == 14 && vela__rt__web_ascii_eq_ci(raw.bytes + pos, "content-length", 14)) {
            int64_t a = colon + 1;
            int64_t b = line_end;
            while (a < b && (raw.bytes[a] == ' ' || raw.bytes[a] == '\t')) a++;
            while (b > a && (raw.bytes[b - 1] == ' ' || raw.bytes[b - 1] == '\t')) b--;
            if (a >= b) return -3;
            int64_t parsed = 0;
            for (int64_t i = a; i < b; i++) {
                char c = raw.bytes[i];
                if (c < '0' || c > '9') return -3;
                int64_t d = (int64_t)(c - '0');
                if (parsed > (INT64_MAX - d) / 10) return -3;
                parsed = parsed * 10 + d;
            }
            if (has_cl && parsed != cl_val) return -3;
            has_cl = true;
            cl_val = parsed;
        } else if (name_len == 17 && vela__rt__web_ascii_eq_ci(raw.bytes + pos, "transfer-encoding", 17)) {
            has_te = true;
            int64_t p = colon + 1;
            int64_t tok_count = 0;
            while (p <= line_end) {
                int64_t comma = p;
                while (comma < line_end && raw.bytes[comma] != ',') {
                    comma++;
                }
                int64_t ta = p;
                int64_t tb = comma;
                while (ta < tb && (raw.bytes[ta] == ' ' || raw.bytes[ta] == '\t')) ta++;
                while (tb > ta && (raw.bytes[tb - 1] == ' ' || raw.bytes[tb - 1] == '\t')) tb--;
                if (ta == tb) return -3;
                tok_count++;
                bool tok_chunked = (tb - ta == 7) && vela__rt__web_ascii_eq_ci(raw.bytes + ta, "chunked", 7);
                if (te_chunked_seen) return -3;
                if (tok_chunked) {
                    te_chunked_seen = true;
                }
                te_chunked_final = tok_chunked;
                p = comma + 1;
            }
            if (tok_count == 0) return -3;
        }
        pos = line_end + 2;
    }
    if (has_te && has_cl) return -3;
    if (has_te) return te_chunked_final ? -2 : -3;
    if (has_cl) return cl_val;
    return -1;
}

static inline vela__rt__text vela__rt__web_http_format_head(
    int64_t status,
    vela__rt__text reason,
    int64_t body_len,
    bool keep_alive,
    bool has_cl,
    bool has_conn,
    vela__rt__region* into
) {
    char status_buf[32];
    char cl_buf[32];
    vela__rt__text status_s = vela__rt__int_view(status_buf, status);
    vela__rt__text cl_s = has_cl ? (vela__rt__text){ "", 0 } : vela__rt__int_view(cl_buf, body_len < 0 ? 0 : body_len);
    int64_t reason_len = reason.len < 0 ? 0 : reason.len;
    if (reason_len > INT64_MAX - 128) {
        vela__rt__out_of_memory();
    }
    const char* conn_hdr = keep_alive ? "Connection: keep-alive\r\n" : "Connection: close\r\n";
    int64_t conn_len = has_conn ? 0 : (keep_alive ? 24 : 19);
    int64_t total = 9 + status_s.len + 1 + reason_len + 2
        + (has_cl ? 0 : (16 + cl_s.len + 2))
        + conn_len;
    char* out = (char*)vela__rt__region_alloc(into, (size_t)total, 1);
    size_t p = 0;
    memcpy(out + p, "HTTP/1.1 ", 9); p += 9;
    memcpy(out + p, status_s.bytes, (size_t)status_s.len); p += (size_t)status_s.len;
    out[p++] = ' ';
    for (int64_t i = 0; i < reason_len; i++) {
        char c = reason.bytes[i];
        out[p++] = (c == '\r' || c == '\n') ? ' ' : c;
    }
    out[p++] = '\r'; out[p++] = '\n';
    if (!has_cl) {
        memcpy(out + p, "Content-Length: ", 16); p += 16;
        memcpy(out + p, cl_s.bytes, (size_t)cl_s.len); p += (size_t)cl_s.len;
        out[p++] = '\r'; out[p++] = '\n';
    }
    if (!has_conn) {
        memcpy(out + p, conn_hdr, (size_t)conn_len); p += (size_t)conn_len;
    }
    return (vela__rt__text){ out, (int64_t)p };
}

static inline bool vela__rt__web_url_needs_decode(vela__rt__text s, bool plus) {
    for (int64_t i = 0; i < s.len; i++) {
        char c = s.bytes[i];
        if (c == '%' || (plus && c == '+')) {
            return true;
        }
    }
    return false;
}

static inline vela__rt__text vela__rt__web_text_lower(vela__rt__text s, vela__rt__region* into) {
    if (s.len <= 0) {
        return (vela__rt__text){ "", 0 };
    }
    char* buf = vela__rt__region_alloc(into, (size_t)s.len, 1);
    for (int64_t i = 0; i < s.len; i++) {
        char c = s.bytes[i];
        buf[i] = (c >= 'A' && c <= 'Z') ? (char)(c + ('a' - 'A')) : c;
    }
    return (vela__rt__text){ buf, s.len };
}

static inline vela__rt__text vela__rt__web_text_trim(vela__rt__text s) {
    int64_t start = 0;
    while (start < s.len && ((unsigned char)s.bytes[start] <= ' ')) {
        start++;
    }
    int64_t end = s.len;
    while (end > start && ((unsigned char)s.bytes[end - 1] <= ' ')) {
        end--;
    }
    return (vela__rt__text){ s.bytes + start, end - start };
}

/* Resolves a path with all symbolic links expanded (realpath); empty text when
   the path doesn't exist or can't be resolved. Used to confine file serving:
   a request path that links outside the served folder then fails the check. */
static inline vela__rt__text vela__rt__web_file_realpath(vela__rt__text path, vela__rt__region* into) {
#if defined(_WIN32)
    (void)path;
    (void)into;
    return (vela__rt__text){ "", 0 };
#else
    if (path.len <= 0) {
        return (vela__rt__text){ "", 0 };
    }
    char* copy = (char*)malloc((size_t)path.len + 1);
    if (copy == NULL) {
        vela__rt__out_of_memory();
    }
    memcpy(copy, path.bytes, (size_t)path.len);
    copy[path.len] = '\0';
    char buffer[4096];
    char* resolved = realpath(copy, buffer);
    free(copy);
    if (resolved == NULL) {
        return (vela__rt__text){ "", 0 };
    }
    return vela__rt__text_in(into, resolved, strlen(resolved));
#endif
}

static inline int vela__rt__web_hex_digit(char c) {
    if (c >= '0' && c <= '9') return c - '0';
    if (c >= 'a' && c <= 'f') return c - 'a' + 10;
    if (c >= 'A' && c <= 'F') return c - 'A' + 10;
    return -1;
}

/* Whether every % in s starts a %XX escape. */
static inline bool vela__rt__web_url_well_formed(vela__rt__text s) {
    for (int64_t i = 0; i < s.len; i++) {
        if (s.bytes[i] == '%') {
            if (i + 2 >= s.len) return false;
            if (vela__rt__web_hex_digit(s.bytes[i + 1]) < 0 || vela__rt__web_hex_digit(s.bytes[i + 2]) < 0) return false;
            i += 2;
        }
    }
    return true;
}

/* s with each %XX turned into its byte, and + into a space when plus is set; a % that starts no escape stays. */
static inline vela__rt__text vela__rt__web_url_decode(vela__rt__text s, bool plus, vela__rt__region* into) {
    if (s.len <= 0) {
        return (vela__rt__text){ "", 0 };
    }
    char* buf = vela__rt__region_alloc(into, (size_t)s.len, 1);
    int64_t n = 0;
    for (int64_t i = 0; i < s.len; i++) {
        char c = s.bytes[i];
        if (c == '%' && i + 2 < s.len) {
            int hi = vela__rt__web_hex_digit(s.bytes[i + 1]);
            int lo = vela__rt__web_hex_digit(s.bytes[i + 2]);
            if (hi >= 0 && lo >= 0) {
                buf[n++] = (char)(hi * 16 + lo);
                i += 2;
                continue;
            }
        }
        buf[n++] = (plus && c == '+') ? ' ' : c;
    }
    return (vela__rt__text){ buf, n };
}

/* Whether s is well-formed UTF-8: no stray or missing continuation bytes, no overlong forms, no surrogates. */
static inline bool vela__rt__web_text_is_utf8(vela__rt__text s) {
    const unsigned char* b = (const unsigned char*)s.bytes;
    int64_t i = 0;
    while (i < s.len) {
        unsigned char c = b[i];
        int64_t need;
        uint32_t code;
        if (c < 0x80) { i++; continue; }
        else if (c >= 0xC2 && c <= 0xDF) { need = 1; code = c & 0x1F; }
        else if (c >= 0xE0 && c <= 0xEF) { need = 2; code = c & 0x0F; }
        else if (c >= 0xF0 && c <= 0xF4) { need = 3; code = c & 0x07; }
        else return false;
        if (i + need >= s.len) return false;
        for (int64_t k = 1; k <= need; k++) {
            if ((b[i + k] & 0xC0) != 0x80) return false;
            code = (code << 6) | (b[i + k] & 0x3F);
        }
        if ((need == 2 && code < 0x800) || (need == 3 && (code < 0x10000 || code > 0x10FFFF)) || (code >= 0xD800 && code <= 0xDFFF)) {
            return false;
        }
        i += need + 1;
    }
    return true;
}

/* Bytes from..to of s, kept within it, with no check for where characters start. */
static inline vela__rt__text vela__rt__web_text_bytes(vela__rt__text s, int64_t from, int64_t to) {
    if (to > s.len) {
        to = s.len;
    }
    if (from < 0) {
        from = 0;
    }
    if (from > to) {
        from = to;
    }
    return (vela__rt__text){ s.bytes + from, to - from };
}

static inline bool vela__rt__web_text_eq_ignore_case(vela__rt__text a, vela__rt__text b) {
    if (a.len != b.len) {
        return false;
    }
    for (int64_t i = 0; i < a.len; i++) {
        char ca = (a.bytes[i] >= 'A' && a.bytes[i] <= 'Z') ? (char)(a.bytes[i] + 32) : a.bytes[i];
        char cb = (b.bytes[i] >= 'A' && b.bytes[i] <= 'Z') ? (char)(b.bytes[i] + 32) : b.bytes[i];
        if (ca != cb) {
            return false;
        }
    }
    return true;
}

static inline int64_t vela__rt__text_rfind(vela__rt__text haystack, vela__rt__text needle) {
    if (needle.len < 0 || haystack.len < 0) return -1;
    if (needle.len == 0) return haystack.len;
    if (haystack.len < needle.len) return -1;
    for (int64_t i = haystack.len - needle.len; i >= 0; i--) {
        if (haystack.bytes[i] == needle.bytes[0] &&
            memcmp(haystack.bytes + i, needle.bytes, (size_t)needle.len) == 0) {
            return i;
        }
    }
    return -1;
}

static inline vela__rt__text vela__rt__text_upper(vela__rt__text s, vela__rt__region* into) {
    if (s.len <= 0) {
        return (vela__rt__text){ "", 0 };
    }
    char* buf = vela__rt__region_alloc(into, (size_t)s.len, 1);
    for (int64_t i = 0; i < s.len; i++) {
        char c = s.bytes[i];
        buf[i] = (c >= 'a' && c <= 'z') ? (char)(c - ('a' - 'A')) : c;
    }
    return (vela__rt__text){ buf, s.len };
}

static inline vela__rt__text vela__rt__text_trim_start(vela__rt__text s) {
    int64_t start = 0;
    while (start < s.len && ((unsigned char)s.bytes[start] <= ' ')) {
        start++;
    }
    return (vela__rt__text){ s.bytes + start, s.len - start };
}

static inline vela__rt__text vela__rt__text_trim_end(vela__rt__text s) {
    int64_t end = s.len;
    while (end > 0 && ((unsigned char)s.bytes[end - 1] <= ' ')) {
        end--;
    }
    return (vela__rt__text){ s.bytes, end };
}

static inline vela__rt__text vela__rt__text_replace(vela__rt__text s, vela__rt__text old_t, vela__rt__text new_t, vela__rt__region* into) {
    if (s.len <= 0) {
        return (vela__rt__text){ "", 0 };
    }
    if (old_t.len <= 0) {
        return vela__rt__text_in(into, s.bytes, (size_t)s.len);
    }
    int64_t count = 0;
    int64_t pos = 0;
    while (pos <= s.len - old_t.len) {
        if (memcmp(s.bytes + pos, old_t.bytes, (size_t)old_t.len) == 0) {
            count++;
            pos += old_t.len;
        } else {
            pos++;
        }
    }
    if (count == 0) {
        return vela__rt__text_in(into, s.bytes, (size_t)s.len);
    }
    if (new_t.len > old_t.len) {
        int64_t grow = new_t.len - old_t.len;
        if (count > (INT64_MAX - s.len) / grow) {
            vela__rt__int_trap("replace: text length overflows", "std/txt.replace");
        }
    }
    int64_t new_len = s.len + count * (new_t.len - old_t.len);
    if (new_len <= 0) {
        return (vela__rt__text){ "", 0 };
    }
    char* buf = vela__rt__region_alloc(into, (size_t)new_len, 1);
    size_t out = 0;
    pos = 0;
    while (pos < s.len) {
        if (pos <= s.len - old_t.len && memcmp(s.bytes + pos, old_t.bytes, (size_t)old_t.len) == 0) {
            if (new_t.len > 0) {
                memcpy(buf + out, new_t.bytes, (size_t)new_t.len);
                out += (size_t)new_t.len;
            }
            pos += old_t.len;
        } else {
            buf[out++] = s.bytes[pos++];
        }
    }
    return (vela__rt__text){ buf, (int64_t)out };
}

static inline vela__rt__text vela__rt__text_repeat(vela__rt__text s, int64_t count, vela__rt__region* into) {
    if (count <= 0 || s.len <= 0) {
        return (vela__rt__text){ "", 0 };
    }
    if (s.len > INT64_MAX / count) {
        vela__rt__int_trap("repeat: text length overflows", "std/txt.repeat");
    }
    int64_t total = s.len * count;
    char* buf = vela__rt__region_alloc(into, (size_t)total, 1);
    for (int64_t i = 0; i < count; i++) {
        memcpy(buf + i * s.len, s.bytes, (size_t)s.len);
    }
    return (vela__rt__text){ buf, total };
}
#endif

#if VELA_RT_NEED_SOCKETS
static inline bool vela__rt__is_interactive(void) {
    if (getenv("VELA_TEST") != NULL) {
        return false;
    }
#if !defined(_WIN32)
    return isatty(0) != 0 && isatty(1) != 0;
#else
    return _isatty(0) != 0 && _isatty(1) != 0;
#endif
}

static inline bool vela__rt__web_is_interactive(void) {
    return vela__rt__is_interactive();
}
#endif

#if VELA_RT_NEED_SYS
typedef struct vela__rt__sys_state {
    int argc;
    char** argv;
} vela__rt__sys_state;

/* Function-local static avoids an unused global in programs not using std/sys. */
static inline vela__rt__sys_state* vela__rt__sys(void) {
    static vela__rt__sys_state state = { 0, NULL };
    return &state;
}

static inline void vela__rt__sys_init(int argc, char** argv) {
    vela__rt__sys_state* s = vela__rt__sys();
    s->argc = argc;
    s->argv = argv;
}

static inline int64_t vela__rt__sys_argc(void) {
    int argc = vela__rt__sys()->argc;
    return argc > 0 ? (int64_t)argc : 0;
}

static inline vela__rt__text vela__rt__sys_arg(int64_t index, vela__rt__region* r) {
    vela__rt__sys_state* s = vela__rt__sys();
    if (s->argv == NULL || index < 0 || index >= (int64_t)s->argc || s->argv[index] == NULL) {
        return (vela__rt__text){ "", 0 };
    }
    const char* arg = s->argv[index];
    return vela__rt__text_in(r, arg, strlen(arg));
}

static inline bool vela__rt__sys_has_env(vela__rt__text key) {
    char* name = vela__rt__path_of(key);
    if (name == NULL) {
        return false;
    }
    bool found = getenv(name) != NULL;
    free(name);
    return found;
}

static inline vela__rt__text vela__rt__sys_get_env(vela__rt__text key, vela__rt__region* r) {
    char* name = vela__rt__path_of(key);
    if (name == NULL) {
        return (vela__rt__text){ "", 0 };
    }
    const char* val = getenv(name);
    free(name);
    if (val == NULL) {
        return (vela__rt__text){ "", 0 };
    }
    return vela__rt__text_in(r, val, strlen(val));
}

static inline vela__rt__text vela__rt__sys_cwd(vela__rt__region* r) {
#if defined(_WIN32)
    (void)r;
    return (vela__rt__text){ "", 0 };
#else
    char stack_buf[4096];
    if (getcwd(stack_buf, sizeof stack_buf) != NULL) {
        return vela__rt__text_in(r, stack_buf, strlen(stack_buf));
    }
    if (errno != ERANGE) {
        return (vela__rt__text){ "", 0 };
    }
    size_t cap = 8192;
    while (cap <= 1048576) {
        char* heap_buf = (char*)malloc(cap);
        if (heap_buf == NULL) {
            vela__rt__out_of_memory();
        }
        if (getcwd(heap_buf, cap) != NULL) {
            vela__rt__text res = vela__rt__text_in(r, heap_buf, strlen(heap_buf));
            free(heap_buf);
            return res;
        }
        int err = errno;
        free(heap_buf);
        if (err != ERANGE) {
            return (vela__rt__text){ "", 0 };
        }
        cap *= 2;
    }
    return (vela__rt__text){ "", 0 };
#endif
}

static inline _Noreturn void vela__rt__sys_exit(int64_t code) {
    fflush(NULL);
    exit((int)code);
}

enum {
    VELA__RT__SYS_PARSE_OK = 0,
    VELA__RT__SYS_PARSE_INVALID = 1,
    VELA__RT__SYS_PARSE_WRONG_TYPE = 2,
};

enum {
    VELA__RT__SYS_ENVS_OK = 0,
    VELA__RT__SYS_ENVS_FILE_NOT_FOUND = 1,
    VELA__RT__SYS_ENVS_INVALID_LINE = 2,
    VELA__RT__SYS_ENVS_MISSING_FIELD = 3,
    VELA__RT__SYS_ENVS_INVALID_VALUE = 4,
};

enum {
    VELA__RT__ENV_CAST_NONE = 0,
    VELA__RT__ENV_CAST_UPPERCASE = 1,
    VELA__RT__ENV_CAST_LOWERCASE = 2,
    VELA__RT__ENV_CAST_CAMELCASE = 3,
    VELA__RT__ENV_CAST_CAPITALCASE = 4,
    VELA__RT__ENV_CAST_PASCALCASE = 5,
    VELA__RT__ENV_CAST_SNAKE_CASE = 6,
};

static inline char vela__rt__ascii_lower(char c) {
    return (c >= 'A' && c <= 'Z') ? (char)(c + ('a' - 'A')) : c;
}

static inline char vela__rt__ascii_upper(char c) {
    return (c >= 'a' && c <= 'z') ? (char)(c - ('a' - 'A')) : c;
}

static inline bool vela__rt__ascii_is_upper(char c) {
    return c >= 'A' && c <= 'Z';
}

static inline bool vela__rt__ascii_is_lower(char c) {
    return c >= 'a' && c <= 'z';
}

static inline bool vela__rt__ascii_is_digit(char c) {
    return c >= '0' && c <= '9';
}

static inline bool vela__rt__ascii_is_alnum(char c) {
    return vela__rt__ascii_is_upper(c) || vela__rt__ascii_is_lower(c) || vela__rt__ascii_is_digit(c);
}

static inline bool vela__rt__ascii_ieq(const char* s, size_t len, const char* lit) {
    size_t lit_len = strlen(lit);
    if (len != lit_len) {
        return false;
    }
    for (size_t i = 0; i < len; i++) {
        if (vela__rt__ascii_lower(s[i]) != lit[i]) {
            return false;
        }
    }
    return true;
}

static inline void vela__rt__sys_trim(const char** ptr, size_t* len) {
    const char* s = *ptr;
    size_t n = *len;
    while (n > 0 && (s[0] == ' ' || s[0] == '\t' || s[0] == '\r' || s[0] == '\n')) {
        s++;
        n--;
    }
    while (n > 0 && (s[n - 1] == ' ' || s[n - 1] == '\t' || s[n - 1] == '\r' || s[n - 1] == '\n')) {
        n--;
    }
    *ptr = s;
    *len = n;
}

static inline bool vela__rt__sys_flag_find(
    vela__rt__text name,
    const char** out_val,
    size_t* out_len
) {
    vela__rt__sys_state* s = vela__rt__sys();
    if (s->argv == NULL || s->argc <= 1) {
        return false;
    }
    size_t nlen = name.len < 0 ? 0 : (size_t)name.len;
    if (nlen == 0) {
        return false;
    }
    bool found = false;
    for (int i = 1; i < s->argc; i++) {
        const char* arg = s->argv[i];
        if (arg == NULL) {
            continue;
        }
        size_t alen = strlen(arg);
        if (alen >= nlen + 1 && arg[nlen] == '=' && memcmp(arg, name.bytes, nlen) == 0) {
            *out_val = arg + nlen + 1;
            *out_len = alen - nlen - 1;
            found = true;
        }
    }
    return found;
}

static inline bool vela__rt__sys_parse_float_lit(const char* s, size_t len, double* out) {
    if (len == 0) {
        return false;
    }
    size_t i = 0;
    if (s[i] == '+' || s[i] == '-') {
        i++;
    }
    size_t whole = 0;
    while (i < len && vela__rt__ascii_is_digit(s[i])) {
        whole++;
        i++;
    }
    bool has_dot = false;
    size_t frac = 0;
    if (i < len && s[i] == '.') {
        has_dot = true;
        i++;
        while (i < len && vela__rt__ascii_is_digit(s[i])) {
            frac++;
            i++;
        }
    }
    if (whole == 0 && frac == 0) {
        return false;
    }
    if (has_dot && frac == 0 && whole == 0) {
        return false;
    }
    bool has_exp = false;
    if (i < len && (s[i] == 'e' || s[i] == 'E')) {
        has_exp = true;
        i++;
        if (i < len && (s[i] == '+' || s[i] == '-')) {
            i++;
        }
        size_t exp_digits = 0;
        while (i < len && vela__rt__ascii_is_digit(s[i])) {
            exp_digits++;
            i++;
        }
        if (exp_digits == 0) {
            return false;
        }
    }
    if (i != len || (!has_dot && !has_exp)) {
        return false;
    }
    char stack_buf[128];
    char* tmp = len < sizeof stack_buf ? stack_buf : (char*)malloc(len + 1);
    if (tmp == NULL) {
        vela__rt__out_of_memory();
    }
    memcpy(tmp, s, len);
    tmp[len] = '\0';
    errno = 0;
    char* end = NULL;
    double val = strtod(tmp, &end);
    bool ok = (end == tmp + len) && errno != ERANGE && isfinite(val);
    if (tmp != stack_buf) {
        free(tmp);
    }
    if (!ok) {
        return false;
    }
    *out = val;
    return true;
}

static inline int vela__rt__sys_parse_i64(
    const char* s,
    size_t len,
    bool parse_similars,
    bool trim_ws,
    int64_t min_v,
    int64_t max_v,
    int64_t* out
) {
    if (trim_ws) {
        vela__rt__sys_trim(&s, &len);
    }
    if (len == 0) {
        return VELA__RT__SYS_PARSE_INVALID;
    }
    const char* isrc = s;
    size_t ilen = len;
    if (isrc[0] == '+' && ilen > 1 && isrc[1] != '-') {
        isrc++;
        ilen--;
    }
    int64_t parsed = 0;
    int st = vela__rt__int_of_text((vela__rt__text){ isrc, (int64_t)ilen }, &parsed);
    if (st == VELA__RT__READ_OK) {
        if (parsed < min_v || parsed > max_v) {
            return VELA__RT__SYS_PARSE_INVALID;
        }
        *out = parsed;
        return VELA__RT__SYS_PARSE_OK;
    }
    if (st == VELA__RT__READ_TOO_LARGE) {
        return VELA__RT__SYS_PARSE_INVALID;
    }
    double fval = 0.0;
    if (vela__rt__sys_parse_float_lit(s, len, &fval)) {
        if (!parse_similars) {
            return VELA__RT__SYS_PARSE_WRONG_TYPE;
        }
        double r = round(fval);
        if (!isfinite(r) || r < (double)min_v) {
            return VELA__RT__SYS_PARSE_INVALID;
        }
        if (max_v == INT64_MAX) {
            if (r >= -(double)INT64_MIN) {
                return VELA__RT__SYS_PARSE_INVALID;
            }
        } else if (r > (double)max_v) {
            return VELA__RT__SYS_PARSE_INVALID;
        }
        *out = (int64_t)r;
        return VELA__RT__SYS_PARSE_OK;
    }
    return VELA__RT__SYS_PARSE_INVALID;
}

static inline int vela__rt__sys_parse_u64_digits(const char* s, size_t len, uint64_t max_v, uint64_t* out) {
    size_t i = 0;
    if (s[0] == '+' && len > 1) {
        i = 1;
    }
    if (i >= len) {
        return VELA__RT__READ_NOT_A_NUMBER;
    }
    uint64_t base = 10u;
    if (len - i > 2 && s[i] == '0') {
        switch (s[i + 1]) {
        case 'x': base = 16u; break;
        case 'o': base = 8u; break;
        case 'b': base = 2u; break;
        default: break;
        }
        if (base != 10u) {
            i += 2;
        }
    }
    uint64_t acc = 0;
    for (; i < len; i++) {
        unsigned char c = (unsigned char)s[i];
        uint64_t digit = base;
        if (c >= '0' && c <= '9') {
            digit = (uint64_t)(c - '0');
        } else if (c >= 'a' && c <= 'f') {
            digit = (uint64_t)(c - 'a') + 10u;
        } else if (c >= 'A' && c <= 'F') {
            digit = (uint64_t)(c - 'A') + 10u;
        }
        if (digit >= base) {
            return VELA__RT__READ_NOT_A_NUMBER;
        }
        if (acc > (max_v - digit) / base) {
            return VELA__RT__READ_TOO_LARGE;
        }
        acc = acc * base + digit;
    }
    *out = acc;
    return VELA__RT__READ_OK;
}

static inline int vela__rt__sys_parse_u64(
    const char* s,
    size_t len,
    bool parse_similars,
    bool trim_ws,
    uint64_t max_v,
    uint64_t* out
) {
    if (trim_ws) {
        vela__rt__sys_trim(&s, &len);
    }
    if (len == 0) {
        return VELA__RT__SYS_PARSE_INVALID;
    }
    uint64_t parsed = 0;
    int st = vela__rt__sys_parse_u64_digits(s, len, max_v, &parsed);
    if (st == VELA__RT__READ_OK) {
        *out = parsed;
        return VELA__RT__SYS_PARSE_OK;
    }
    if (st == VELA__RT__READ_TOO_LARGE) {
        return VELA__RT__SYS_PARSE_INVALID;
    }
    double fval = 0.0;
    if (vela__rt__sys_parse_float_lit(s, len, &fval)) {
        if (!parse_similars) {
            return VELA__RT__SYS_PARSE_WRONG_TYPE;
        }
        double r = round(fval);
        if (!isfinite(r) || r < 0.0) {
            return VELA__RT__SYS_PARSE_INVALID;
        }
        if (max_v == UINT64_MAX) {
            if (r >= ldexp(1.0, 64)) {
                return VELA__RT__SYS_PARSE_INVALID;
            }
        } else if (r > (double)max_v) {
            return VELA__RT__SYS_PARSE_INVALID;
        }
        *out = (uint64_t)r;
        return VELA__RT__SYS_PARSE_OK;
    }
    return VELA__RT__SYS_PARSE_INVALID;
}

static inline int vela__rt__sys_parse_f64(
    const char* s,
    size_t len,
    bool parse_similars,
    bool trim_ws,
    bool is_f32,
    double* out
) {
    if (trim_ws) {
        vela__rt__sys_trim(&s, &len);
    }
    if (len == 0) {
        return VELA__RT__SYS_PARSE_INVALID;
    }
    double fval = 0.0;
    if (vela__rt__sys_parse_float_lit(s, len, &fval)) {
        if (is_f32 && !isfinite((float)fval)) {
            return VELA__RT__SYS_PARSE_INVALID;
        }
        *out = fval;
        return VELA__RT__SYS_PARSE_OK;
    }
    const char* isrc = s;
    size_t ilen = len;
    if (isrc[0] == '+' && ilen > 1 && isrc[1] != '-') {
        isrc++;
        ilen--;
    }
    int64_t ival = 0;
    if (vela__rt__int_of_text((vela__rt__text){ isrc, (int64_t)ilen }, &ival) == VELA__RT__READ_OK) {
        if (!parse_similars) {
            return VELA__RT__SYS_PARSE_WRONG_TYPE;
        }
        double d = (double)ival;
        if (is_f32 && !isfinite((float)d)) {
            return VELA__RT__SYS_PARSE_INVALID;
        }
        *out = d;
        return VELA__RT__SYS_PARSE_OK;
    }
    uint64_t uval = 0;
    if (vela__rt__sys_parse_u64_digits(s, len, UINT64_MAX, &uval) == VELA__RT__READ_OK) {
        if (!parse_similars) {
            return VELA__RT__SYS_PARSE_WRONG_TYPE;
        }
        double d = (double)uval;
        if (is_f32 && !isfinite((float)d)) {
            return VELA__RT__SYS_PARSE_INVALID;
        }
        *out = d;
        return VELA__RT__SYS_PARSE_OK;
    }
    return VELA__RT__SYS_PARSE_INVALID;
}

static inline int vela__rt__sys_parse_bool(
    const char* s,
    size_t len,
    bool parse_similars,
    bool trim_ws,
    bool* out
) {
    if (trim_ws) {
        vela__rt__sys_trim(&s, &len);
    }
    if (len == 0) {
        return VELA__RT__SYS_PARSE_INVALID;
    }
    if (len == 4 && memcmp(s, "true", 4) == 0) {
        *out = true;
        return VELA__RT__SYS_PARSE_OK;
    }
    if (len == 5 && memcmp(s, "false", 5) == 0) {
        *out = false;
        return VELA__RT__SYS_PARSE_OK;
    }
    if (vela__rt__ascii_ieq(s, len, "true") || vela__rt__ascii_ieq(s, len, "1")
        || vela__rt__ascii_ieq(s, len, "yes") || vela__rt__ascii_ieq(s, len, "on"))
    {
        if (!parse_similars) {
            return VELA__RT__SYS_PARSE_WRONG_TYPE;
        }
        *out = true;
        return VELA__RT__SYS_PARSE_OK;
    }
    if (vela__rt__ascii_ieq(s, len, "false") || vela__rt__ascii_ieq(s, len, "0")
        || vela__rt__ascii_ieq(s, len, "no") || vela__rt__ascii_ieq(s, len, "off"))
    {
        if (!parse_similars) {
            return VELA__RT__SYS_PARSE_WRONG_TYPE;
        }
        *out = false;
        return VELA__RT__SYS_PARSE_OK;
    }
    return VELA__RT__SYS_PARSE_INVALID;
}

static inline int vela__rt__sys_parse_char(
    const char* s,
    size_t len,
    bool parse_similars,
    bool trim_ws,
    uint8_t* out
) {
    (void)parse_similars;
    if (trim_ws) {
        vela__rt__sys_trim(&s, &len);
    }
    if (len == 1) {
        *out = (uint8_t)s[0];
        return VELA__RT__SYS_PARSE_OK;
    }
    if (len == 0) {
        return VELA__RT__SYS_PARSE_INVALID;
    }
    return VELA__RT__SYS_PARSE_WRONG_TYPE;
}

static inline vela__rt__text vela__rt__sys_parse_text(
    const char* s,
    size_t len,
    bool trim_ws,
    vela__rt__region* r
) {
    if (trim_ws) {
        vela__rt__sys_trim(&s, &len);
    }
    return vela__rt__text_in(r, s, len);
}

static inline char* vela__rt__sys_cast_key(const char* key, size_t len, int mode) {
    if (mode == VELA__RT__ENV_CAST_NONE) {
        char* out = (char*)malloc(len + 1);
        if (out == NULL) {
            vela__rt__out_of_memory();
        }
        if (len > 0) {
            memcpy(out, key, len);
        }
        out[len] = '\0';
        return out;
    }
    if (mode == VELA__RT__ENV_CAST_UPPERCASE) {
        char* out = (char*)malloc(len + 1);
        if (out == NULL) {
            vela__rt__out_of_memory();
        }
        for (size_t i = 0; i < len; i++) {
            out[i] = vela__rt__ascii_upper(key[i]);
        }
        out[len] = '\0';
        return out;
    }
    if (mode == VELA__RT__ENV_CAST_LOWERCASE) {
        char* out = (char*)malloc(len + 1);
        if (out == NULL) {
            vela__rt__out_of_memory();
        }
        for (size_t i = 0; i < len; i++) {
            out[i] = vela__rt__ascii_lower(key[i]);
        }
        out[len] = '\0';
        return out;
    }
    if (mode == VELA__RT__ENV_CAST_CAPITALCASE) {
        char* out = (char*)malloc(len + 1);
        if (out == NULL) {
            vela__rt__out_of_memory();
        }
        bool seen_first = false;
        for (size_t i = 0; i < len; i++) {
            char c = key[i];
            if (!seen_first && (vela__rt__ascii_is_lower(c) || vela__rt__ascii_is_upper(c))) {
                out[i] = vela__rt__ascii_upper(c);
                seen_first = true;
            } else {
                out[i] = vela__rt__ascii_lower(c);
            }
        }
        out[len] = '\0';
        return out;
    }
    /* Word-based modes: CAMELCASE, PASCALCASE, SNAKE_CASE. Worst case inserts '_' before capitals. */
    char* out = (char*)malloc(len * 2 + 1);
    if (out == NULL) {
        vela__rt__out_of_memory();
    }
    size_t pos = 0;
    size_t word_index = 0;
    size_t i = 0;
    while (i < len) {
        while (i < len && !vela__rt__ascii_is_alnum(key[i])) {
            i++;
        }
        if (i >= len) {
            break;
        }
        size_t wstart = i;
        while (i < len && vela__rt__ascii_is_alnum(key[i])) {
            size_t prev = i;
            i++;
            if (i < len && vela__rt__ascii_is_upper(key[i])) {
                bool prev_lower_or_digit = vela__rt__ascii_is_lower(key[prev]) || vela__rt__ascii_is_digit(key[prev]);
                bool acronym_end = vela__rt__ascii_is_upper(key[prev])
                    && (i + 1 < len && vela__rt__ascii_is_lower(key[i + 1]));
                if (prev_lower_or_digit || acronym_end) {
                    break;
                }
            }
        }
        size_t wlen = i - wstart;
        if (mode == VELA__RT__ENV_CAST_SNAKE_CASE) {
            if (word_index > 0) {
                out[pos++] = '_';
            }
            for (size_t j = 0; j < wlen; j++) {
                out[pos++] = vela__rt__ascii_lower(key[wstart + j]);
            }
        } else {
            bool cap_first = (mode == VELA__RT__ENV_CAST_PASCALCASE) || (word_index > 0);
            for (size_t j = 0; j < wlen; j++) {
                out[pos++] = (j == 0 && cap_first)
                    ? vela__rt__ascii_upper(key[wstart + j])
                    : vela__rt__ascii_lower(key[wstart + j]);
            }
        }
        word_index++;
    }
    out[pos] = '\0';
    return out;
}

typedef struct vela__rt__env_kv {
    char* key;
    char* val;
    size_t val_len;
} vela__rt__env_kv;

typedef struct vela__rt__env_list {
    vela__rt__env_kv* items;
    size_t count;
    size_t cap;
} vela__rt__env_list;

static inline void vela__rt__env_list_free(vela__rt__env_list* list) {
    if (list == NULL || list->items == NULL) {
        return;
    }
    for (size_t i = 0; i < list->count; i++) {
        free(list->items[i].key);
        free(list->items[i].val);
    }
    free(list->items);
    list->items = NULL;
    list->count = 0;
    list->cap = 0;
}

static inline void vela__rt__env_list_push(
    vela__rt__env_list* list,
    char* key,
    char* val,
    size_t val_len
) {
    if (list->count == list->cap) {
        size_t next = list->cap == 0 ? 16 : list->cap * 2;
        vela__rt__env_kv* resized = (vela__rt__env_kv*)realloc(list->items, next * sizeof(vela__rt__env_kv));
        if (resized == NULL) {
            vela__rt__out_of_memory();
        }
        list->items = resized;
        list->cap = next;
    }
    list->items[list->count].key = key;
    list->items[list->count].val = val;
    list->items[list->count].val_len = val_len;
    list->count++;
}

static inline int vela__rt__sys_read_dotenv(vela__rt__text path, vela__rt__env_list* out) {
    out->items = NULL;
    out->count = 0;
    out->cap = 0;
    char* p = vela__rt__path_of(path);
    if (p == NULL) {
        return VELA__RT__SYS_ENVS_FILE_NOT_FOUND;
    }
    FILE* f = fopen(p, "rb");
    free(p);
    if (f == NULL) {
        return VELA__RT__SYS_ENVS_FILE_NOT_FOUND;
    }
    size_t cap = 4096;
    size_t len = 0;
    char* buf = (char*)malloc(cap);
    if (buf == NULL) {
        fclose(f);
        vela__rt__out_of_memory();
    }
    for (;;) {
        if (len == cap) {
            if (cap > SIZE_MAX / 2) {
                free(buf);
                fclose(f);
                vela__rt__out_of_memory();
            }
            cap *= 2;
            char* next = (char*)realloc(buf, cap);
            if (next == NULL) {
                free(buf);
                fclose(f);
                vela__rt__out_of_memory();
            }
            buf = next;
        }
        size_t got = fread(buf + len, 1, cap - len, f);
        len += got;
        if (got == 0) {
            if (ferror(f)) {
                free(buf);
                fclose(f);
                return VELA__RT__SYS_ENVS_FILE_NOT_FOUND;
            }
            break;
        }
    }
    fclose(f);

    size_t i = 0;
    if (len >= 3 && (unsigned char)buf[0] == 0xEF && (unsigned char)buf[1] == 0xBB && (unsigned char)buf[2] == 0xBF) {
        i = 3;
    }
    while (i < len) {
        while (i < len && (buf[i] == ' ' || buf[i] == '\t' || buf[i] == '\r' || buf[i] == '\n')) {
            i++;
        }
        if (i >= len) {
            break;
        }
        if (buf[i] == '#') {
            while (i < len && buf[i] != '\n') {
                i++;
            }
            continue;
        }
        if (len - i > 6 && memcmp(buf + i, "export", 6) == 0 && (buf[i + 6] == ' ' || buf[i + 6] == '\t')) {
            i += 6;
            while (i < len && (buf[i] == ' ' || buf[i] == '\t')) {
                i++;
            }
        }
        size_t kstart = i;
        while (i < len && buf[i] != '=' && buf[i] != '\n' && buf[i] != '\r') {
            i++;
        }
        if (i >= len || buf[i] != '=') {
            free(buf);
            vela__rt__env_list_free(out);
            return VELA__RT__SYS_ENVS_INVALID_LINE;
        }
        size_t kend = i;
        while (kend > kstart && (buf[kend - 1] == ' ' || buf[kend - 1] == '\t')) {
            kend--;
        }
        if (kend == kstart) {
            free(buf);
            vela__rt__env_list_free(out);
            return VELA__RT__SYS_ENVS_INVALID_LINE;
        }
        i++; /* skip '=' */
        while (i < len && (buf[i] == ' ' || buf[i] == '\t')) {
            i++;
        }
        char* val_buf = NULL;
        size_t vlen = 0;
        if (i < len && (buf[i] == '"' || buf[i] == '\'')) {
            char quote = buf[i++];
            size_t vcap = 64;
            val_buf = (char*)malloc(vcap);
            if (val_buf == NULL) {
                free(buf);
                vela__rt__env_list_free(out);
                vela__rt__out_of_memory();
            }
            bool closed = false;
            while (i < len) {
                char c = buf[i++];
                if (c == quote) {
                    closed = true;
                    break;
                }
                if (quote == '"' && c == '\\' && i < len) {
                    char esc = buf[i++];
                    switch (esc) {
                    case 'n': c = '\n'; break;
                    case 'r': c = '\r'; break;
                    case 't': c = '\t'; break;
                    case '\\': c = '\\'; break;
                    case '"': c = '"'; break;
                    default: c = esc; break;
                    }
                }
                if (vlen + 1 >= vcap) {
                    vcap *= 2;
                    char* nv = (char*)realloc(val_buf, vcap);
                    if (nv == NULL) {
                        free(val_buf);
                        free(buf);
                        vela__rt__env_list_free(out);
                        vela__rt__out_of_memory();
                    }
                    val_buf = nv;
                }
                val_buf[vlen++] = c;
            }
            if (!closed) {
                free(val_buf);
                free(buf);
                vela__rt__env_list_free(out);
                return VELA__RT__SYS_ENVS_INVALID_LINE;
            }
            val_buf[vlen] = '\0';
            while (i < len && (buf[i] == ' ' || buf[i] == '\t')) {
                i++;
            }
            if (i < len && buf[i] == '#') {
                while (i < len && buf[i] != '\n') {
                    i++;
                }
            } else if (i < len && buf[i] != '\r' && buf[i] != '\n') {
                free(val_buf);
                free(buf);
                vela__rt__env_list_free(out);
                return VELA__RT__SYS_ENVS_INVALID_LINE;
            }
        } else {
            size_t vstart = i;
            size_t vend = i;
            while (i < len && buf[i] != '\n' && buf[i] != '\r') {
                if (buf[i] == '#' && (i == vstart || buf[i - 1] == ' ' || buf[i - 1] == '\t')) {
                    while (i < len && buf[i] != '\n') {
                        i++;
                    }
                    break;
                }
                i++;
                vend = i;
            }
            while (vend > vstart && (buf[vend - 1] == ' ' || buf[vend - 1] == '\t')) {
                vend--;
            }
            vlen = vend - vstart;
            val_buf = (char*)malloc(vlen + 1);
            if (val_buf == NULL) {
                free(buf);
                vela__rt__env_list_free(out);
                vela__rt__out_of_memory();
            }
            if (vlen > 0) {
                memcpy(val_buf, buf + vstart, vlen);
            }
            val_buf[vlen] = '\0';
        }
        size_t klen = kend - kstart;
        char* key_buf = (char*)malloc(klen + 1);
        if (key_buf == NULL) {
            free(val_buf);
            free(buf);
            vela__rt__env_list_free(out);
            vela__rt__out_of_memory();
        }
        memcpy(key_buf, buf + kstart, klen);
        key_buf[klen] = '\0';
        vela__rt__env_list_push(out, key_buf, val_buf, vlen);
    }
    free(buf);
    return VELA__RT__SYS_ENVS_OK;
}

static inline bool vela__rt__sys_lookup_kv(
    const vela__rt__env_list* list,
    int mode,
    const char* target,
    const char** out_val,
    size_t* out_len
) {
    for (size_t idx = list->count; idx > 0; idx--) {
        const vela__rt__env_kv* kv = &list->items[idx - 1];
        bool matched;
        if (mode == VELA__RT__ENV_CAST_NONE) {
            matched = strcmp(kv->key, target) == 0;
        } else {
            char* casted = vela__rt__sys_cast_key(kv->key, strlen(kv->key), mode);
            matched = strcmp(casted, target) == 0;
            free(casted);
        }
        if (matched) {
            *out_val = kv->val;
            *out_len = kv->val_len;
            return true;
        }
    }
    return false;
}

static inline bool vela__rt__sys_lookup_os_env(
    int mode,
    const char* target,
    const char** out_val,
    size_t* out_len
) {
    if (mode == VELA__RT__ENV_CAST_NONE) {
        const char* val = getenv(target);
        if (val == NULL) {
            return false;
        }
        *out_val = val;
        *out_len = strlen(val);
        return true;
    }
#if defined(_WIN32)
    (void)target;
    (void)out_val;
    (void)out_len;
    return false;
#else
    extern char** environ;
    if (environ == NULL) {
        return false;
    }
    for (char** ep = environ; *ep != NULL; ep++) {
        const char* entry = *ep;
        const char* eq = strchr(entry, '=');
        if (eq == NULL) {
            continue;
        }
        size_t klen = (size_t)(eq - entry);
        char* casted = vela__rt__sys_cast_key(entry, klen, mode);
        bool matched = strcmp(casted, target) == 0;
        free(casted);
        if (matched) {
            *out_val = eq + 1;
            *out_len = strlen(eq + 1);
            return true;
        }
    }
    return false;
#endif
}
#endif

#if VELA_RT_NEED_TIME
static inline int64_t vela__rt__time_now_ms(void) {
    struct timespec ts;
    clock_gettime(CLOCK_REALTIME, &ts);
    return (int64_t)ts.tv_sec * INT64_C(1000) + (int64_t)(ts.tv_nsec / 1000000);
}

static inline int64_t vela__rt__time_now_unix(void) {
    struct timespec ts;
    clock_gettime(CLOCK_REALTIME, &ts);
    return (int64_t)ts.tv_sec;
}

static inline int64_t vela__rt__time_monotonic_ns(void) {
    struct timespec ts;
#if defined(CLOCK_MONOTONIC)
    if (clock_gettime(CLOCK_MONOTONIC, &ts) == 0) {
        return (int64_t)ts.tv_sec * INT64_C(1000000000) + (int64_t)ts.tv_nsec;
    }
#endif
    clock_gettime(CLOCK_REALTIME, &ts);
    return (int64_t)ts.tv_sec * INT64_C(1000000000) + (int64_t)ts.tv_nsec;
}

static inline int64_t vela__rt__time_monotonic_ms(void) {
    return vela__rt__time_monotonic_ns() / INT64_C(1000000);
}

static inline void vela__rt__time_sleep_ms(int64_t ms) {
    if (ms <= 0) {
        return;
    }
    struct timespec req;
    req.tv_sec = (time_t)(ms / 1000);
    req.tv_nsec = (long)((ms % 1000) * 1000000L);
    while (nanosleep(&req, &req) == -1 && errno == EINTR) {
    }
}
#endif

#if VELA_RT_NEED_RANDOM
typedef struct vela__rt__rng {
    uint64_t s[2];
} vela__rt__rng;

static inline uint64_t vela__rt__splitmix64(uint64_t* x) {
    uint64_t z = (*x += UINT64_C(0x9e3779b97f4a7c15));
    z = (z ^ (z >> 30)) * UINT64_C(0xbf58476d1ce4e5b9);
    z = (z ^ (z >> 27)) * UINT64_C(0x94d049bb133111eb);
    return z ^ (z >> 31);
}

static inline void vela__rt__rng_seed(vela__rt__rng* rng, uint64_t seed) {
    uint64_t sm = seed == 0 ? UINT64_C(0x853c49e6748fea9b) : seed;
    rng->s[0] = vela__rt__splitmix64(&sm);
    rng->s[1] = vela__rt__splitmix64(&sm);
    if (rng->s[0] == 0 && rng->s[1] == 0) {
        rng->s[0] = UINT64_C(0x853c49e6748fea9b);
    }
}

static inline uint64_t vela__rt__rng_next_u64(vela__rt__rng* rng) {
    const uint64_t s0 = rng->s[0];
    uint64_t s1 = rng->s[1];
    const uint64_t result = ((s0 + s1) << 17 | (s0 + s1) >> (64 - 17)) + s0;
    s1 ^= s0;
    rng->s[0] = (s0 << 49 | s0 >> (64 - 49)) ^ s1 ^ (s1 << 21);
    rng->s[1] = (s1 << 28 | s1 >> (64 - 28));
    return result;
}

static inline vela__rt__rng* vela__rt__get_global_rng(void) {
    static _Thread_local vela__rt__rng global_rng = { { 0, 0 } };
    static _Thread_local bool global_inited = false;
    if (!global_inited) {
        uint64_t seed = vela__rt__hash_seed();
        vela__rt__rng_seed(&global_rng, seed);
        global_inited = true;
    }
    return &global_rng;
}

static inline int64_t vela__rt__random_u64_range(vela__rt__rng* rng, int64_t min_v, int64_t max_v) {
    if (min_v > max_v) {
        vela__rt__int_trap("random_int: min is greater than max", "random_int");
    }
    uint64_t span = (uint64_t)max_v - (uint64_t)min_v;
    if (span == UINT64_MAX) {
        return (int64_t)vela__rt__rng_next_u64(rng);
    }
    uint64_t range = span + 1;
    uint64_t threshold = (UINT64_MAX - range + 1) % range;
    uint64_t r;
    do {
        r = vela__rt__rng_next_u64(rng);
    } while (r < threshold);
    return (int64_t)((uint64_t)min_v + (r % range));
}

static inline int64_t vela__rt__random_int(int64_t min_v, int64_t max_v) {
    return vela__rt__random_u64_range(vela__rt__get_global_rng(), min_v, max_v);
}

static inline double vela__rt__random_float(void) {
    uint64_t v = vela__rt__rng_next_u64(vela__rt__get_global_rng());
    return (double)(v >> 11) * (1.0 / 9007199254740992.0);
}

static inline bool vela__rt__random_bool(void) {
    return (vela__rt__rng_next_u64(vela__rt__get_global_rng()) & 1) != 0;
}

typedef struct vela__rt__rng_table {
    vela__rt__rng** slots;
    size_t len;
    size_t cap;
    pthread_mutex_t lock;
} vela__rt__rng_table;

static inline vela__rt__rng_table* vela__rt__rng_slots(void) {
    static vela__rt__rng_table table = { NULL, 0, 0, PTHREAD_MUTEX_INITIALIZER };
    return &table;
}

static inline vela__rt__rng* vela__rt__rng_at(int64_t handle) {
    vela__rt__rng_table* table = vela__rt__rng_slots();
    pthread_mutex_lock(&table->lock);
    vela__rt__rng* rng = (handle >= 0 && (size_t)handle < table->len) ? table->slots[handle] : NULL;
    pthread_mutex_unlock(&table->lock);
    return rng;
}

static inline int64_t vela__rt__rng_new(int64_t seed) {
    vela__rt__rng_table* table = vela__rt__rng_slots();
    uint64_t s = seed == 0 ? vela__rt__hash_seed() : (uint64_t)seed;
    vela__rt__rng* rng = (vela__rt__rng*)malloc(sizeof(vela__rt__rng));
    if (rng == NULL) {
        vela__rt__out_of_memory();
    }
    vela__rt__rng_seed(rng, s);
    pthread_mutex_lock(&table->lock);
    if (table->len == table->cap) {
        size_t next_cap = table->cap == 0 ? 64 : table->cap * 2;
        vela__rt__rng** next = (vela__rt__rng**)realloc(table->slots, next_cap * sizeof(vela__rt__rng*));
        if (next == NULL) {
            pthread_mutex_unlock(&table->lock);
            free(rng);
            vela__rt__out_of_memory();
        }
        table->slots = next;
        table->cap = next_cap;
    }
    size_t idx = table->len++;
    table->slots[idx] = rng;
    pthread_mutex_unlock(&table->lock);
    return (int64_t)idx;
}

static inline int64_t vela__rt__rng_next_int(int64_t handle, int64_t min_v, int64_t max_v) {
    vela__rt__rng* rng = vela__rt__rng_at(handle);
    return vela__rt__random_u64_range(rng != NULL ? rng : vela__rt__get_global_rng(), min_v, max_v);
}

static inline double vela__rt__rng_next_float(int64_t handle) {
    vela__rt__rng* rng = vela__rt__rng_at(handle);
    uint64_t v = vela__rt__rng_next_u64(rng != NULL ? rng : vela__rt__get_global_rng());
    return (double)(v >> 11) * (1.0 / 9007199254740992.0);
}

static inline bool vela__rt__rng_next_bool(int64_t handle) {
    vela__rt__rng* rng = vela__rt__rng_at(handle);
    return (vela__rt__rng_next_u64(rng != NULL ? rng : vela__rt__get_global_rng()) & 1) != 0;
}
#endif

#if VELA_RT_NEED_GUI
static inline bool vela__rt__gui_is_interactive(void) {
    if (getenv("VELA_TEST") != NULL) {
        return false;
    }
#if VELA_HAS_DLFCN && !defined(_WIN32)
    const char* d = getenv("DISPLAY");
    const char* w = getenv("WAYLAND_DISPLAY");
    if ((!d || d[0] == '\0') && (!w || w[0] == '\0')) {
        return false;
    }
    return isatty(0) != 0 && isatty(1) != 0;
#else
    return false;
#endif
}
#endif

#if VELA_RT_NEED_SOCKETS
/* ==================== WebSocket Helpers (RFC 6455) ==================== */

static inline uint32_t vela__rt__sha1_rol(uint32_t value, uint32_t bits) {
    return (value << bits) | (value >> (32 - bits));
}

static inline void vela__rt__sha1_process_block(uint32_t state[5], const uint8_t block[64]) {
    uint32_t w[80];
    for (int t = 0; t < 16; t++) {
        w[t] = ((uint32_t)block[t * 4] << 24) |
               ((uint32_t)block[t * 4 + 1] << 16) |
               ((uint32_t)block[t * 4 + 2] << 8) |
               ((uint32_t)block[t * 4 + 3]);
    }
    for (int t = 16; t < 80; t++) {
        w[t] = vela__rt__sha1_rol(w[t - 3] ^ w[t - 8] ^ w[t - 14] ^ w[t - 16], 1);
    }

    uint32_t a = state[0];
    uint32_t b = state[1];
    uint32_t c = state[2];
    uint32_t d = state[3];
    uint32_t e = state[4];

    for (int t = 0; t < 80; t++) {
        uint32_t f, k;
        if (t < 20) {
            f = (b & c) | ((~b) & d);
            k = 0x5A827999;
        } else if (t < 40) {
            f = b ^ c ^ d;
            k = 0x6ED9EBA1;
        } else if (t < 60) {
            f = (b & c) | (b & d) | (c & d);
            k = 0x8F1BBCDC;
        } else {
            f = b ^ c ^ d;
            k = 0xCA62C1D6;
        }
        uint32_t temp = vela__rt__sha1_rol(a, 5) + f + e + k + w[t];
        e = d;
        d = c;
        c = vela__rt__sha1_rol(b, 30);
        b = a;
        a = temp;
    }

    state[0] += a;
    state[1] += b;
    state[2] += c;
    state[3] += d;
    state[4] += e;
}

static inline void vela__rt__sha1(const uint8_t* data, size_t len, uint8_t hash[20]) {
    uint32_t state[5] = { 0x67452301, 0xEFCDAB89, 0x98BADCFE, 0x10325476, 0xC3D2E1F0 };
    uint64_t total_bits = (uint64_t)len * 8;
    size_t offset = 0;
    while (len >= 64) {
        vela__rt__sha1_process_block(state, data + offset);
        offset += 64;
        len -= 64;
    }
    uint8_t block[64];
    memcpy(block, data + offset, len);
    block[len++] = 0x80;
    if (len > 56) {
        memset(block + len, 0, 64 - len);
        vela__rt__sha1_process_block(state, block);
        len = 0;
    }
    memset(block + len, 0, 56 - len);
    for (int t = 0; t < 8; t++) {
        block[56 + t] = (uint8_t)((total_bits >> (56 - t * 8)) & 0xFF);
    }
    vela__rt__sha1_process_block(state, block);

    for (int t = 0; t < 5; t++) {
        hash[t * 4] = (uint8_t)((state[t] >> 24) & 0xFF);
        hash[t * 4 + 1] = (uint8_t)((state[t] >> 16) & 0xFF);
        hash[t * 4 + 2] = (uint8_t)((state[t] >> 8) & 0xFF);
        hash[t * 4 + 3] = (uint8_t)(state[t] & 0xFF);
    }
}

static const char vela__rt__base64_chars[] =
    "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

static inline size_t vela__rt__base64_encode(const uint8_t* data, size_t len, char* out) {
    size_t out_len = 0;
    for (size_t i = 0; i < len; i += 3) {
        uint32_t v = (uint32_t)data[i] << 16;
        if (i + 1 < len) v |= (uint32_t)data[i + 1] << 8;
        if (i + 2 < len) v |= (uint32_t)data[i + 2];

        out[out_len++] = vela__rt__base64_chars[(v >> 18) & 0x3F];
        out[out_len++] = vela__rt__base64_chars[(v >> 12) & 0x3F];
        out[out_len++] = (i + 1 < len) ? vela__rt__base64_chars[(v >> 6) & 0x3F] : '=';
        out[out_len++] = (i + 2 < len) ? vela__rt__base64_chars[v & 0x3F] : '=';
    }
    return out_len;
}

static const char vela__rt__ws_guid[] = "258EAFA5-E914-47DA-95CA-C5AB0DC85B11";

static inline vela__rt__text vela__rt__web_ws_accept_key(vela__rt__text key, vela__rt__region* into) {
    if (key.len <= 0) {
        return (vela__rt__text){ "", 0 };
    }
    size_t total_in = (size_t)key.len + sizeof(vela__rt__ws_guid) - 1;
    uint8_t* combined = (uint8_t*)malloc(total_in);
    if (!combined) {
        vela__rt__out_of_memory();
    }
    memcpy(combined, key.bytes, (size_t)key.len);
    memcpy(combined + key.len, vela__rt__ws_guid, sizeof(vela__rt__ws_guid) - 1);

    uint8_t hash[20];
    vela__rt__sha1(combined, total_in, hash);
    free(combined);

    char* out = (char*)vela__rt__region_alloc(into, 28, 1);
    size_t out_len = vela__rt__base64_encode(hash, 20, out);
    return (vela__rt__text){ .bytes = out, .len = (int64_t)out_len };
}

static inline vela__rt__text vela__rt__web_ws_encode_frame(int64_t opcode, vela__rt__text payload, bool fin, bool mask, vela__rt__region* into) {
    size_t header_len = 2;
    if (payload.len >= 126 && payload.len <= 65535) {
        header_len += 2;
    } else if (payload.len > 65535) {
        header_len += 8;
    }
    if (mask) {
        header_len += 4;
    }

    size_t total_len = header_len + (size_t)payload.len;
    char* buf = (char*)vela__rt__region_alloc(into, total_len, 1);

    uint8_t b0 = (fin ? 0x80 : 0x00) | ((uint8_t)opcode & 0x0F);
    uint8_t b1 = mask ? 0x80 : 0x00;

    size_t pos = 2;
    if (payload.len < 126) {
        b1 |= (uint8_t)payload.len;
    } else if (payload.len <= 65535) {
        b1 |= 126;
        buf[pos++] = (char)((payload.len >> 8) & 0xFF);
        buf[pos++] = (char)(payload.len & 0xFF);
    } else {
        b1 |= 127;
        for (int i = 7; i >= 0; i--) {
            buf[pos++] = (char)(((uint64_t)payload.len >> (i * 8)) & 0xFF);
        }
    }
    buf[0] = (char)b0;
    buf[1] = (char)b1;

    if (mask) {
        uint8_t mask_key[4] = { 0x37, 0xFA, 0x21, 0x3D };
        memcpy(buf + pos, mask_key, 4);
        pos += 4;
        for (int64_t i = 0; i < payload.len; i++) {
            buf[pos + i] = (char)((uint8_t)payload.bytes[i] ^ mask_key[i % 4]);
        }
    } else if (payload.len > 0) {
        memcpy(buf + pos, payload.bytes, (size_t)payload.len);
    }

    return (vela__rt__text){ .bytes = buf, .len = (int64_t)total_len };
}

static inline vela__rt__text vela__rt__web_ws_encode_close(int64_t code, vela__rt__text reason, bool mask, vela__rt__region* into) {
    size_t payload_len = 2 + (reason.len > 0 ? (size_t)reason.len : 0);
    char* payload = (char*)malloc(payload_len);
    if (!payload) vela__rt__out_of_memory();
    payload[0] = (char)((code >> 8) & 0xFF);
    payload[1] = (char)(code & 0xFF);
    if (reason.len > 0) {
        memcpy(payload + 2, reason.bytes, (size_t)reason.len);
    }
    vela__rt__text p = { .bytes = payload, .len = (int64_t)payload_len };
    vela__rt__text frame = vela__rt__web_ws_encode_frame(8, p, true, mask, into);
    free(payload);
    return frame;
}

static inline int64_t vela__rt__web_ws_frame_info(vela__rt__text raw) {
    if (raw.len < 2) return 0;
    bool mask = ((uint8_t)raw.bytes[1] & 0x80) != 0;
    int len_code = (uint8_t)raw.bytes[1] & 0x7F;
    int64_t header_size = 2 + (mask ? 4 : 0);
    int64_t payload_len = len_code;

    if (len_code == 126) {
        header_size += 2;
        if (raw.len < header_size) return 0;
        payload_len = ((uint8_t)raw.bytes[2] << 8) | (uint8_t)raw.bytes[3];
    } else if (len_code == 127) {
        header_size += 8;
        if (raw.len < header_size) return 0;
        payload_len = 0;
        for (int i = 0; i < 8; i++) {
            payload_len = (payload_len << 8) | (uint8_t)raw.bytes[2 + i];
        }
    }
    if (raw.len < header_size + payload_len) return 0;
    return header_size + payload_len;
}

static inline int64_t vela__rt__web_ws_frame_opcode(vela__rt__text raw) {
    if (raw.len < 1) return 0;
    return (uint8_t)raw.bytes[0] & 0x0F;
}

static inline vela__rt__text vela__rt__web_ws_frame_payload(vela__rt__text raw, vela__rt__region* into) {
    if (raw.len < 2) return (vela__rt__text){ "", 0 };
    bool mask = ((uint8_t)raw.bytes[1] & 0x80) != 0;
    int len_code = (uint8_t)raw.bytes[1] & 0x7F;
    int64_t header_size = 2;
    int64_t payload_len = len_code;

    if (len_code == 126) {
        header_size += 2;
        payload_len = ((uint8_t)raw.bytes[2] << 8) | (uint8_t)raw.bytes[3];
    } else if (len_code == 127) {
        header_size += 8;
        payload_len = 0;
        for (int i = 0; i < 8; i++) {
            payload_len = (payload_len << 8) | (uint8_t)raw.bytes[2 + i];
        }
    }
    int64_t mask_offset = header_size;
    if (mask) {
        header_size += 4;
    }
    if (payload_len <= 0 || raw.len < header_size + payload_len) {
        return (vela__rt__text){ "", 0 };
    }

    uint8_t opcode = (uint8_t)raw.bytes[0] & 0x0F;
    int64_t start = header_size;
    int64_t out_len = payload_len;
    if (opcode == 8 && payload_len >= 2) {
        start += 2;
        out_len -= 2;
    }

    char* buf = (char*)vela__rt__region_alloc(into, (size_t)out_len, 1);
    if (mask) {
        const uint8_t* mask_key = (const uint8_t*)(raw.bytes + mask_offset);
        for (int64_t i = 0; i < out_len; i++) {
            int64_t orig_idx = (opcode == 8 && payload_len >= 2) ? (i + 2) : i;
            buf[i] = (char)((uint8_t)raw.bytes[start + i] ^ mask_key[orig_idx % 4]);
        }
    } else {
        memcpy(buf, raw.bytes + start, (size_t)out_len);
    }

    return (vela__rt__text){ .bytes = buf, .len = out_len };
}

static inline int64_t vela__rt__web_ws_frame_close_code(vela__rt__text raw) {
    if (raw.len < 2) return 1000;
    bool mask = ((uint8_t)raw.bytes[1] & 0x80) != 0;
    int len_code = (uint8_t)raw.bytes[1] & 0x7F;
    int64_t header_size = 2;
    int64_t payload_len = len_code;

    if (len_code == 126) {
        header_size += 2;
        payload_len = ((uint8_t)raw.bytes[2] << 8) | (uint8_t)raw.bytes[3];
    } else if (len_code == 127) {
        header_size += 8;
        payload_len = 0;
        for (int i = 0; i < 8; i++) {
            payload_len = (payload_len << 8) | (uint8_t)raw.bytes[2 + i];
        }
    }
    int64_t mask_offset = header_size;
    if (mask) {
        header_size += 4;
    }
    if (payload_len < 2 || raw.len < header_size + 2) {
        return 1000;
    }

    uint8_t b0 = (uint8_t)raw.bytes[header_size];
    uint8_t b1 = (uint8_t)raw.bytes[header_size + 1];
    if (mask) {
        const uint8_t* mask_key = (const uint8_t*)(raw.bytes + mask_offset);
        b0 ^= mask_key[0];
        b1 ^= mask_key[1];
    }
    return ((int64_t)b0 << 8) | b1;
}
#endif

#if VELA_RT_NEED_GUI
/* ==================== Standard GUI Library (std/gui) ==================== */

#define VELA__RT__GUI_MAX_WINDOWS 16
#define VELA__RT__GUI_EVENT_QUEUE_SIZE 64

static const uint8_t vela__rt__gui_font[96][8] = {
    { 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00 }, /* 32 ' ' */
    { 0x18, 0x18, 0x18, 0x18, 0x18, 0x00, 0x18, 0x00 }, /* 33 '!' */
    { 0x66, 0x66, 0x24, 0x00, 0x00, 0x00, 0x00, 0x00 }, /* 34 '"' */
    { 0x24, 0x7E, 0x24, 0x24, 0x7E, 0x24, 0x00, 0x00 }, /* 35 '#' */
    { 0x18, 0x3E, 0x60, 0x3C, 0x06, 0x7C, 0x18, 0x00 }, /* 36 '$' */
    { 0x62, 0x64, 0x08, 0x10, 0x26, 0x46, 0x00, 0x00 }, /* 37 '%' */
    { 0x38, 0x6C, 0x38, 0x76, 0xCE, 0xCC, 0x76, 0x00 }, /* 38 '&' */
    { 0x18, 0x18, 0x08, 0x00, 0x00, 0x00, 0x00, 0x00 }, /* 39 "'" */
    { 0x0C, 0x18, 0x30, 0x30, 0x30, 0x18, 0x0C, 0x00 }, /* 40 '(' */
    { 0x30, 0x18, 0x0C, 0x0C, 0x0C, 0x18, 0x30, 0x00 }, /* 41 ')' */
    { 0x00, 0x24, 0x18, 0x7E, 0x18, 0x24, 0x00, 0x00 }, /* 42 '*' */
    { 0x00, 0x18, 0x18, 0x7E, 0x18, 0x18, 0x00, 0x00 }, /* 43 '+' */
    { 0x00, 0x00, 0x00, 0x00, 0x18, 0x18, 0x08, 0x10 }, /* 44 ',' */
    { 0x00, 0x00, 0x00, 0x7E, 0x00, 0x00, 0x00, 0x00 }, /* 45 '-' */
    { 0x00, 0x00, 0x00, 0x00, 0x00, 0x18, 0x18, 0x00 }, /* 46 '.' */
    { 0x02, 0x06, 0x0C, 0x18, 0x30, 0x60, 0x40, 0x00 }, /* 47 '/' */
    { 0x3C, 0x66, 0x6E, 0x76, 0x66, 0x66, 0x3C, 0x00 }, /* 48 '0' */
    { 0x18, 0x38, 0x18, 0x18, 0x18, 0x18, 0x7E, 0x00 }, /* 49 '1' */
    { 0x3C, 0x66, 0x06, 0x1C, 0x30, 0x66, 0x7E, 0x00 }, /* 50 '2' */
    { 0x3C, 0x66, 0x06, 0x1C, 0x06, 0x66, 0x3C, 0x00 }, /* 51 '3' */
    { 0x0C, 0x1C, 0x34, 0x64, 0x7E, 0x04, 0x04, 0x00 }, /* 52 '4' */
    { 0x7E, 0x60, 0x7C, 0x06, 0x06, 0x66, 0x3C, 0x00 }, /* 53 '5' */
    { 0x1C, 0x30, 0x60, 0x7C, 0x66, 0x66, 0x3C, 0x00 }, /* 54 '6' */
    { 0x7E, 0x06, 0x0C, 0x18, 0x30, 0x30, 0x30, 0x00 }, /* 55 '7' */
    { 0x3C, 0x66, 0x66, 0x3C, 0x66, 0x66, 0x3C, 0x00 }, /* 56 '8' */
    { 0x3C, 0x66, 0x66, 0x3E, 0x06, 0x0C, 0x38, 0x00 }, /* 57 '9' */
    { 0x00, 0x18, 0x18, 0x00, 0x18, 0x18, 0x00, 0x00 }, /* 58 ':' */
    { 0x00, 0x18, 0x18, 0x00, 0x18, 0x18, 0x08, 0x10 }, /* 59 ';' */
    { 0x0C, 0x18, 0x30, 0x60, 0x30, 0x18, 0x0C, 0x00 }, /* 60 '<' */
    { 0x00, 0x7E, 0x00, 0x7E, 0x00, 0x00, 0x00, 0x00 }, /* 61 '=' */
    { 0x30, 0x18, 0x0C, 0x06, 0x0C, 0x18, 0x30, 0x00 }, /* 62 '>' */
    { 0x3C, 0x66, 0x06, 0x1C, 0x18, 0x00, 0x18, 0x00 }, /* 63 '?' */
    { 0x3C, 0x66, 0x6E, 0x6A, 0x6E, 0x60, 0x3C, 0x00 }, /* 64 '@' */
    { 0x18, 0x3C, 0x66, 0x66, 0x7E, 0x66, 0x66, 0x00 }, /* 65 'A' */
    { 0x7C, 0x66, 0x66, 0x7C, 0x66, 0x66, 0x7C, 0x00 }, /* 66 'B' */
    { 0x3C, 0x66, 0x60, 0x60, 0x60, 0x66, 0x3C, 0x00 }, /* 67 'C' */
    { 0x78, 0x6C, 0x66, 0x66, 0x66, 0x6C, 0x78, 0x00 }, /* 68 'D' */
    { 0x7E, 0x60, 0x60, 0x7C, 0x60, 0x60, 0x7E, 0x00 }, /* 69 'E' */
    { 0x7E, 0x60, 0x60, 0x7C, 0x60, 0x60, 0x60, 0x00 }, /* 70 'F' */
    { 0x3C, 0x66, 0x60, 0x6E, 0x66, 0x66, 0x3E, 0x00 }, /* 71 'G' */
    { 0x66, 0x66, 0x66, 0x7E, 0x66, 0x66, 0x66, 0x00 }, /* 72 'H' */
    { 0x3C, 0x18, 0x18, 0x18, 0x18, 0x18, 0x3C, 0x00 }, /* 73 'I' */
    { 0x1E, 0x06, 0x06, 0x06, 0x06, 0x66, 0x3C, 0x00 }, /* 74 'J' */
    { 0x66, 0x6C, 0x78, 0x70, 0x78, 0x6C, 0x66, 0x00 }, /* 75 'K' */
    { 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x7E, 0x00 }, /* 76 'L' */
    { 0x63, 0x77, 0x7F, 0x6B, 0x63, 0x63, 0x63, 0x00 }, /* 77 'M' */
    { 0x66, 0x76, 0x7E, 0x7E, 0x6E, 0x66, 0x66, 0x00 }, /* 78 'N' */
    { 0x3C, 0x66, 0x66, 0x66, 0x66, 0x66, 0x3C, 0x00 }, /* 79 'O' */
    { 0x7C, 0x66, 0x66, 0x7C, 0x60, 0x60, 0x60, 0x00 }, /* 80 'P' */
    { 0x3C, 0x66, 0x66, 0x66, 0x6E, 0x3C, 0x0E, 0x00 }, /* 81 'Q' */
    { 0x7C, 0x66, 0x66, 0x7C, 0x78, 0x6C, 0x66, 0x00 }, /* 82 'R' */
    { 0x3C, 0x66, 0x60, 0x3C, 0x06, 0x66, 0x3C, 0x00 }, /* 83 'S' */
    { 0x7E, 0x18, 0x18, 0x18, 0x18, 0x18, 0x18, 0x00 }, /* 84 'T' */
    { 0x66, 0x66, 0x66, 0x66, 0x66, 0x66, 0x3C, 0x00 }, /* 85 'U' */
    { 0x66, 0x66, 0x66, 0x66, 0x66, 0x3C, 0x18, 0x00 }, /* 86 'V' */
    { 0x63, 0x63, 0x63, 0x6B, 0x7F, 0x77, 0x63, 0x00 }, /* 87 'W' */
    { 0x66, 0x66, 0x3C, 0x18, 0x3C, 0x66, 0x66, 0x00 }, /* 88 'X' */
    { 0x66, 0x66, 0x66, 0x3C, 0x18, 0x18, 0x18, 0x00 }, /* 89 'Y' */
    { 0x7E, 0x06, 0x0C, 0x18, 0x30, 0x60, 0x7E, 0x00 }, /* 90 'Z' */
    { 0x3C, 0x30, 0x30, 0x30, 0x30, 0x30, 0x3C, 0x00 }, /* 91 '[' */
    { 0x40, 0x60, 0x30, 0x18, 0x0C, 0x06, 0x02, 0x00 }, /* 92 '\\' */
    { 0x3C, 0x0C, 0x0C, 0x0C, 0x0C, 0x0C, 0x3C, 0x00 }, /* 93 ']' */
    { 0x18, 0x3C, 0x66, 0x00, 0x00, 0x00, 0x00, 0x00 }, /* 94 '^' */
    { 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x7E, 0x00 }, /* 95 '_' */
    { 0x18, 0x0C, 0x06, 0x00, 0x00, 0x00, 0x00, 0x00 }, /* 96 '`' */
    { 0x00, 0x00, 0x3C, 0x06, 0x3E, 0x66, 0x3E, 0x00 }, /* 97 'a' */
    { 0x60, 0x60, 0x7C, 0x66, 0x66, 0x66, 0x7C, 0x00 }, /* 98 'b' */
    { 0x00, 0x00, 0x3C, 0x66, 0x60, 0x66, 0x3C, 0x00 }, /* 99 'c' */
    { 0x06, 0x06, 0x3E, 0x66, 0x66, 0x66, 0x3E, 0x00 }, /* 100 'd' */
    { 0x00, 0x00, 0x3C, 0x66, 0x7E, 0x60, 0x3C, 0x00 }, /* 101 'e' */
    { 0x1C, 0x30, 0x78, 0x30, 0x30, 0x30, 0x30, 0x00 }, /* 102 'f' */
    { 0x00, 0x00, 0x3E, 0x66, 0x66, 0x3E, 0x06, 0x3C }, /* 103 'g' */
    { 0x60, 0x60, 0x7C, 0x66, 0x66, 0x66, 0x66, 0x00 }, /* 104 'h' */
    { 0x18, 0x00, 0x38, 0x18, 0x18, 0x18, 0x3C, 0x00 }, /* 105 'i' */
    { 0x0C, 0x00, 0x0C, 0x0C, 0x0C, 0x6C, 0x38, 0x00 }, /* 106 'j' */
    { 0x60, 0x60, 0x66, 0x6C, 0x78, 0x6C, 0x66, 0x00 }, /* 107 'k' */
    { 0x38, 0x18, 0x18, 0x18, 0x18, 0x18, 0x3C, 0x00 }, /* 108 'l' */
    { 0x00, 0x00, 0x66, 0x7F, 0x7F, 0x6B, 0x63, 0x00 }, /* 109 'm' */
    { 0x00, 0x00, 0x7C, 0x66, 0x66, 0x66, 0x66, 0x00 }, /* 110 'n' */
    { 0x00, 0x00, 0x3C, 0x66, 0x66, 0x66, 0x3C, 0x00 }, /* 111 'o' */
    { 0x00, 0x00, 0x7C, 0x66, 0x66, 0x7C, 0x60, 0x60 }, /* 112 'p' */
    { 0x00, 0x00, 0x3E, 0x66, 0x66, 0x3E, 0x06, 0x06 }, /* 113 'q' */
    { 0x00, 0x00, 0x6C, 0x76, 0x60, 0x60, 0x60, 0x00 }, /* 114 'r' */
    { 0x00, 0x00, 0x3E, 0x60, 0x3C, 0x06, 0x7C, 0x00 }, /* 115 's' */
    { 0x30, 0x30, 0x78, 0x30, 0x30, 0x34, 0x18, 0x00 }, /* 116 't' */
    { 0x00, 0x00, 0x66, 0x66, 0x66, 0x66, 0x3E, 0x00 }, /* 117 'u' */
    { 0x00, 0x00, 0x66, 0x66, 0x66, 0x3C, 0x18, 0x00 }, /* 118 'v' */
    { 0x00, 0x00, 0x63, 0x6B, 0x7F, 0x77, 0x63, 0x00 }, /* 119 'w' */
    { 0x00, 0x00, 0x66, 0x3C, 0x18, 0x3C, 0x66, 0x00 }, /* 120 'x' */
    { 0x00, 0x00, 0x66, 0x66, 0x66, 0x3E, 0x06, 0x3C }, /* 121 'y' */
    { 0x00, 0x00, 0x7E, 0x0C, 0x18, 0x30, 0x7E, 0x00 }, /* 122 'z' */
    { 0x0E, 0x18, 0x18, 0x70, 0x18, 0x18, 0x0E, 0x00 }, /* 123 '{' */
    { 0x18, 0x18, 0x18, 0x18, 0x18, 0x18, 0x18, 0x00 }, /* 124 '|' */
    { 0x70, 0x18, 0x18, 0x0E, 0x18, 0x18, 0x70, 0x00 }, /* 125 '}' */
    { 0x36, 0x5C, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00 }, /* 126 '~' */
    { 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00 }, /* 127 '\x7F' */
};

#define VELA__X11_KEY_PRESS_MASK      (1L << 0)
#define VELA__X11_KEY_RELEASE_MASK    (1L << 1)
#define VELA__X11_BUTTON_PRESS_MASK   (1L << 2)
#define VELA__X11_BUTTON_RELEASE_MASK (1L << 3)
#define VELA__X11_POINTER_MOTION_MASK (1L << 6)
#define VELA__X11_EXPOSURE_MASK       (1L << 15)
#define VELA__X11_STRUCTURE_NOTIFY    (1L << 17)

typedef struct vela__rt__x11_image_s {
    int width, height;
    int xoffset;
    int format;
    char *data;
    int byte_order;
    int bitmap_unit;
    int bitmap_bit_order;
    int bitmap_pad;
    int depth;
    int bytes_per_line;
    int bits_per_pixel;
    unsigned long red_mask;
    unsigned long green_mask;
    unsigned long blue_mask;
    char *obdata;
    struct {
        struct vela__rt__x11_image_s* (*create_image)(void);
        int (*destroy_image)(struct vela__rt__x11_image_s*);
    } f;
} vela__rt__x11_image;

typedef union {
    int type;
    char pad[192];
} vela__rt__x11_event;

typedef struct {
    int64_t handle;
    char* title;
    int64_t width;
    int64_t height;
    bool is_open;
    uint32_t* framebuffer; /* RGBA 0xRRGGBBAA */
    int event_head;
    int event_tail;
    int event_count;
    int64_t events[VELA__RT__GUI_EVENT_QUEUE_SIZE][4]; /* [type, a1, a2, a3] */
    int64_t current_event[4];
    void* x11_display;
    unsigned long x11_window;
    void* x11_gc;
    vela__rt__x11_image* x11_ximage;
    uint32_t* x11_buffer;
    unsigned long wm_delete_window;
} vela__rt__gui_window;

#if VELA_HAS_DLFCN
typedef struct {
    void* lib;
    void* (*XOpenDisplay)(const char*);
    int (*XCloseDisplay)(void*);
    int (*XDefaultScreen)(void*);
    unsigned long (*XRootWindow)(void*, int);
    unsigned long (*XCreateSimpleWindow)(void*, unsigned long, int, int, unsigned int, unsigned int, unsigned int, unsigned long, unsigned long);
    int (*XStoreName)(void*, unsigned long, const char*);
    int (*XSelectInput)(void*, unsigned long, long);
    int (*XMapWindow)(void*, unsigned long);
    unsigned long (*XInternAtom)(void*, const char*, int);
    int (*XSetWMProtocols)(void*, unsigned long, unsigned long*, int);
    void* (*XCreateGC)(void*, unsigned long, unsigned long, void*);
    int (*XFreeGC)(void*, void*);
    int (*XDestroyWindow)(void*, unsigned long);
    void* (*XDefaultVisual)(void*, int);
    int (*XDefaultDepth)(void*, int);
    vela__rt__x11_image* (*XCreateImage)(void*, void*, unsigned int, int, int, char*, unsigned int, unsigned int, int, int);
    int (*XPutImage)(void*, unsigned long, void*, vela__rt__x11_image*, int, int, int, int, unsigned int, unsigned int);
    int (*XPending)(void*);
    int (*XNextEvent)(void*, vela__rt__x11_event*);
    int (*XFlush)(void*);
} vela__rt__x11_api;

static vela__rt__x11_api vela__rt__x11 = {0};
static bool vela__rt__x11_loaded = false;

static inline bool vela__rt__init_x11(void) {
    if (vela__rt__x11_loaded) return vela__rt__x11.lib != NULL;
    vela__rt__x11_loaded = true;
    void* lib = dlopen("libX11.so.6", RTLD_LAZY);
    if (!lib) lib = dlopen("libX11.so", RTLD_LAZY);
    if (!lib) return false;
    vela__rt__x11.lib = lib;

    #define VELA_LOAD_X(fn) do { \
        void* sym = dlsym(lib, #fn); \
        if (!sym) { dlclose(lib); vela__rt__x11.lib = NULL; return false; } \
        memcpy(&vela__rt__x11.fn, &sym, sizeof(vela__rt__x11.fn)); \
    } while(0)

    VELA_LOAD_X(XOpenDisplay);
    VELA_LOAD_X(XCloseDisplay);
    VELA_LOAD_X(XDefaultScreen);
    VELA_LOAD_X(XRootWindow);
    VELA_LOAD_X(XCreateSimpleWindow);
    VELA_LOAD_X(XStoreName);
    VELA_LOAD_X(XSelectInput);
    VELA_LOAD_X(XMapWindow);
    VELA_LOAD_X(XInternAtom);
    VELA_LOAD_X(XSetWMProtocols);
    VELA_LOAD_X(XCreateGC);
    VELA_LOAD_X(XFreeGC);
    VELA_LOAD_X(XDestroyWindow);
    VELA_LOAD_X(XDefaultVisual);
    VELA_LOAD_X(XDefaultDepth);
    VELA_LOAD_X(XCreateImage);
    VELA_LOAD_X(XPutImage);
    VELA_LOAD_X(XPending);
    VELA_LOAD_X(XNextEvent);
    VELA_LOAD_X(XFlush);

    #undef VELA_LOAD_X
    return true;
}
#endif

static vela__rt__gui_window vela__rt__gui_windows[VELA__RT__GUI_MAX_WINDOWS];
static bool vela__rt__gui_initialized = false;

static inline void vela__rt__gui_init_subsystem(void) {
    if (!vela__rt__gui_initialized) {
        memset(vela__rt__gui_windows, 0, sizeof(vela__rt__gui_windows));
        vela__rt__gui_initialized = true;
    }
}

static inline vela__rt__gui_window* vela__rt__gui_window_get(int64_t handle) {
    if (handle < 1 || handle > VELA__RT__GUI_MAX_WINDOWS) return NULL;
    vela__rt__gui_window* win = &vela__rt__gui_windows[handle - 1];
    if (!win->is_open || win->framebuffer == NULL) return NULL;
    return win;
}

static inline void vela__rt__gui_window_push_event_internal(vela__rt__gui_window* win, int64_t type, int64_t a1, int64_t a2, int64_t a3) {
    if (win->event_count >= VELA__RT__GUI_EVENT_QUEUE_SIZE) return;
    win->events[win->event_tail][0] = type;
    win->events[win->event_tail][1] = a1;
    win->events[win->event_tail][2] = a2;
    win->events[win->event_tail][3] = a3;
    win->event_tail = (win->event_tail + 1) % VELA__RT__GUI_EVENT_QUEUE_SIZE;
    win->event_count++;
}

static inline void vela__rt__gui_window_resize_internal(vela__rt__gui_window* win, int64_t new_w, int64_t new_h) {
    if (new_w <= 0 || new_h <= 0) return;
    uint32_t* new_fb = (uint32_t*)calloc((size_t)(new_w * new_h), sizeof(uint32_t));
    if (!new_fb) return;
    free(win->framebuffer);
    win->framebuffer = new_fb;
    win->width = new_w;
    win->height = new_h;
#if VELA_HAS_DLFCN
    if (win->x11_display && win->x11_ximage) {
        win->x11_ximage->data = NULL;
        if (win->x11_ximage->f.destroy_image) {
            win->x11_ximage->f.destroy_image(win->x11_ximage);
        }
        win->x11_ximage = NULL;
        if (win->x11_buffer) {
            free(win->x11_buffer);
        }
        win->x11_buffer = (uint32_t*)malloc((size_t)(new_w * new_h) * sizeof(uint32_t));
        int screen = vela__rt__x11.XDefaultScreen(win->x11_display);
        void* visual = vela__rt__x11.XDefaultVisual(win->x11_display, screen);
        int depth = vela__rt__x11.XDefaultDepth(win->x11_display, screen);
        win->x11_ximage = vela__rt__x11.XCreateImage(win->x11_display, visual, (unsigned int)depth, 2 /* ZPixmap */, 0, (char*)win->x11_buffer, (unsigned int)new_w, (unsigned int)new_h, 32, (int)(new_w * 4));
    }
#endif
}

static inline int64_t vela__rt__gui_window_open(vela__rt__text title, int64_t width, int64_t height) {
    vela__rt__gui_init_subsystem();
    if (width <= 0) width = 800;
    if (height <= 0) height = 600;

    int slot_idx = -1;
    for (int i = 0; i < VELA__RT__GUI_MAX_WINDOWS; i++) {
        if (!vela__rt__gui_windows[i].is_open) {
            slot_idx = i;
            break;
        }
    }
    if (slot_idx < 0) return -1;

    vela__rt__gui_window* win = &vela__rt__gui_windows[slot_idx];
    memset(win, 0, sizeof(*win));
    win->handle = (int64_t)(slot_idx + 1);
    win->width = width;
    win->height = height;
    win->framebuffer = (uint32_t*)calloc((size_t)(width * height), sizeof(uint32_t));
    if (!win->framebuffer) return -1;

    if (title.len > 0) {
        win->title = (char*)malloc((size_t)title.len + 1);
        if (win->title) {
            memcpy(win->title, title.bytes, (size_t)title.len);
            win->title[title.len] = '\0';
        }
    }
    win->is_open = true;

    /* Enqueue initial Redraw event */
    vela__rt__gui_window_push_event_internal(win, 8, 0, 0, 0);

#if VELA_HAS_DLFCN
    /* When not running in automated tests, try connecting to desktop display */
    if (getenv("VELA_TEST") == NULL) {
        if (vela__rt__init_x11()) {
            const char* dname = getenv("DISPLAY");
            void* dpy = vela__rt__x11.XOpenDisplay(dname);
            if (!dpy && (!dname || dname[0] == '\0')) {
                dpy = vela__rt__x11.XOpenDisplay(":0");
                if (!dpy) {
                    dpy = vela__rt__x11.XOpenDisplay(":1");
                }
            }
            if (dpy) {
                int screen = vela__rt__x11.XDefaultScreen(dpy);
                unsigned long root = vela__rt__x11.XRootWindow(dpy, screen);
                void* visual = vela__rt__x11.XDefaultVisual(dpy, screen);
                int depth = vela__rt__x11.XDefaultDepth(dpy, screen);
                unsigned long xwin = vela__rt__x11.XCreateSimpleWindow(dpy, root, 100, 100, (unsigned int)width, (unsigned int)height, 0, 0, 0);
                if (win->title) {
                    vela__rt__x11.XStoreName(dpy, xwin, win->title);
                }
                unsigned long wm_del = vela__rt__x11.XInternAtom(dpy, "WM_DELETE_WINDOW", 0);
                vela__rt__x11.XSetWMProtocols(dpy, xwin, &wm_del, 1);
                long mask = VELA__X11_EXPOSURE_MASK | VELA__X11_KEY_PRESS_MASK | VELA__X11_KEY_RELEASE_MASK |
                            VELA__X11_BUTTON_PRESS_MASK | VELA__X11_BUTTON_RELEASE_MASK |
                            VELA__X11_POINTER_MOTION_MASK | VELA__X11_STRUCTURE_NOTIFY;
                vela__rt__x11.XSelectInput(dpy, xwin, mask);
                void* gc = vela__rt__x11.XCreateGC(dpy, xwin, 0, NULL);
                win->x11_buffer = (uint32_t*)malloc((size_t)(width * height) * sizeof(uint32_t));
                vela__rt__x11_image* img = (gc && win->x11_buffer) ? vela__rt__x11.XCreateImage(dpy, visual, (unsigned int)depth, 2 /* ZPixmap */, 0, (char*)win->x11_buffer, (unsigned int)width, (unsigned int)height, 32, (int)(width * 4)) : NULL;
                if (gc && win->x11_buffer && img) {
                    vela__rt__x11.XMapWindow(dpy, xwin);
                    vela__rt__x11.XFlush(dpy);

                    win->x11_display = dpy;
                    win->x11_window = xwin;
                    win->x11_gc = gc;
                    win->x11_ximage = img;
                    win->wm_delete_window = wm_del;
                } else {
                    if (gc) vela__rt__x11.XFreeGC(dpy, gc);
                    if (win->x11_buffer) {
                        free(win->x11_buffer);
                        win->x11_buffer = NULL;
                    }
                    vela__rt__x11.XDestroyWindow(dpy, xwin);
                    vela__rt__x11.XCloseDisplay(dpy);
                }
            }
        }
    }
#endif

    return win->handle;
}

static inline void vela__rt__gui_window_close(int64_t handle) {
    vela__rt__gui_window* win = vela__rt__gui_window_get(handle);
    if (!win) return;
    win->is_open = false;
#if VELA_HAS_DLFCN
    if (win->x11_display) {
        if (win->x11_gc) {
            vela__rt__x11.XFreeGC(win->x11_display, win->x11_gc);
            win->x11_gc = NULL;
        }
        if (win->x11_ximage) {
            win->x11_ximage->data = NULL;
            if (win->x11_ximage->f.destroy_image) {
                win->x11_ximage->f.destroy_image(win->x11_ximage);
            }
            win->x11_ximage = NULL;
        }
        if (win->x11_buffer) {
            free(win->x11_buffer);
            win->x11_buffer = NULL;
        }
        if (win->x11_window) {
            vela__rt__x11.XDestroyWindow(win->x11_display, win->x11_window);
            win->x11_window = 0;
        }
        vela__rt__x11.XCloseDisplay(win->x11_display);
        win->x11_display = NULL;
    }
#endif
    if (win->framebuffer) {
        free(win->framebuffer);
        win->framebuffer = NULL;
    }
    if (win->title) {
        free(win->title);
        win->title = NULL;
    }
}

static inline bool vela__rt__gui_window_is_open(int64_t handle) {
    vela__rt__gui_window* win = vela__rt__gui_window_get(handle);
    return win != NULL && win->is_open;
}

static inline void vela__rt__gui_window_push_event(int64_t handle, int64_t type, int64_t a1, int64_t a2, int64_t a3) {
    vela__rt__gui_window* win = vela__rt__gui_window_get(handle);
    if (!win) return;
    vela__rt__gui_window_push_event_internal(win, type, a1, a2, a3);
}

static inline int64_t vela__rt__gui_window_poll_event(int64_t handle) {
    vela__rt__gui_window* win = vela__rt__gui_window_get(handle);
    if (!win) return 0;

#if VELA_HAS_DLFCN
    if (win->x11_display) {
        while (vela__rt__x11.XPending(win->x11_display) > 0) {
            vela__rt__x11_event ev;
            vela__rt__x11.XNextEvent(win->x11_display, &ev);
            if (ev.type == 12 /* Expose */) {
                vela__rt__gui_window_push_event_internal(win, 8, 0, 0, 0); /* Redraw */
            } else if (ev.type == 4 /* ButtonPress */) {
                int x = *(const int*)(ev.pad + 64);
                int y = *(const int*)(ev.pad + 68);
                unsigned int button = *(const unsigned int*)(ev.pad + 84);
                vela__rt__gui_window_push_event_internal(win, 1, x, y, (int64_t)button); /* MouseDown */
            } else if (ev.type == 5 /* ButtonRelease */) {
                int x = *(const int*)(ev.pad + 64);
                int y = *(const int*)(ev.pad + 68);
                unsigned int button = *(const unsigned int*)(ev.pad + 84);
                vela__rt__gui_window_push_event_internal(win, 2, x, y, (int64_t)button); /* MouseUp */
            } else if (ev.type == 6 /* MotionNotify */) {
                int x = *(const int*)(ev.pad + 64);
                int y = *(const int*)(ev.pad + 68);
                vela__rt__gui_window_push_event_internal(win, 3, x, y, 0); /* MouseMove */
            } else if (ev.type == 2 /* KeyPress */) {
                unsigned int keycode = *(const unsigned int*)(ev.pad + 84);
                unsigned int state = *(const unsigned int*)(ev.pad + 80);
                vela__rt__gui_window_push_event_internal(win, 4, (int64_t)keycode, (int64_t)state, 0); /* KeyDown */
            } else if (ev.type == 3 /* KeyRelease */) {
                unsigned int keycode = *(const unsigned int*)(ev.pad + 84);
                unsigned int state = *(const unsigned int*)(ev.pad + 80);
                vela__rt__gui_window_push_event_internal(win, 5, (int64_t)keycode, (int64_t)state, 0); /* KeyUp */
            } else if (ev.type == 22 /* ConfigureNotify */) {
                int w = *(const int*)(ev.pad + 56);
                int h = *(const int*)(ev.pad + 60);
                if (w != win->width || h != win->height) {
                    vela__rt__gui_window_resize_internal(win, w, h);
                    vela__rt__gui_window_push_event_internal(win, 6, w, h, 0); /* Resize */
                }
            } else if (ev.type == 33 /* ClientMessage */) {
                unsigned long data0 = *(const unsigned long*)(ev.pad + 56);
                if (data0 == win->wm_delete_window) {
                    vela__rt__gui_window_push_event_internal(win, 7, 0, 0, 0); /* CloseRequested */
                }
            }
        }
    }
#endif

    if (win->event_count == 0) {
        memset(win->current_event, 0, sizeof(win->current_event));
#if VELA_HAS_DLFCN
        if (win->x11_display) {
            poll(NULL, 0, 8);
        }
#endif
        return 0;
    }
    win->current_event[0] = win->events[win->event_head][0];
    win->current_event[1] = win->events[win->event_head][1];
    win->current_event[2] = win->events[win->event_head][2];
    win->current_event[3] = win->events[win->event_head][3];
    win->event_head = (win->event_head + 1) % VELA__RT__GUI_EVENT_QUEUE_SIZE;
    win->event_count--;
    return win->current_event[0];
}

static inline int64_t vela__rt__gui_window_event_arg(int64_t handle, int64_t idx) {
    vela__rt__gui_window* win = vela__rt__gui_window_get(handle);
    if (!win || idx < 1 || idx > 3) return 0;
    return win->current_event[idx];
}

static inline void vela__rt__gui_window_present(int64_t handle) {
    vela__rt__gui_window* win = vela__rt__gui_window_get(handle);
    if (!win || !win->is_open) return;
#if VELA_HAS_DLFCN
    if (win->x11_display && win->x11_window && win->x11_gc && win->x11_ximage && win->x11_buffer) {
        size_t total = (size_t)(win->width * win->height);
        for (size_t i = 0; i < total; i++) {
            uint32_t c = win->framebuffer[i];
            /* Convert RGBA (0xRRGGBBAA) to 24/32-bit TrueColor BGRX (0x00RRGGBB) */
            win->x11_buffer[i] = (c >> 8);
        }
        vela__rt__x11.XPutImage(win->x11_display, win->x11_window, win->x11_gc, win->x11_ximage, 0, 0, 0, 0, (unsigned int)win->width, (unsigned int)win->height);
        vela__rt__x11.XFlush(win->x11_display);
    }
#endif
}

static inline void vela__rt__gui_canvas_clear(int64_t handle, int64_t r, int64_t g, int64_t b, int64_t a) {
    vela__rt__gui_window* win = vela__rt__gui_window_get(handle);
    if (!win) return;
    uint32_t c = ((uint32_t)(r & 0xFF) << 24) | ((uint32_t)(g & 0xFF) << 16) | ((uint32_t)(b & 0xFF) << 8) | (uint32_t)(a & 0xFF);
    size_t total = (size_t)(win->width * win->height);
    for (size_t i = 0; i < total; i++) {
        win->framebuffer[i] = c;
    }
}

static inline void vela__rt__gui_canvas_draw_pixel(int64_t handle, int64_t x, int64_t y, int64_t r, int64_t g, int64_t b, int64_t a) {
    vela__rt__gui_window* win = vela__rt__gui_window_get(handle);
    if (!win || x < 0 || x >= win->width || y < 0 || y >= win->height) return;
    uint32_t c = ((uint32_t)(r & 0xFF) << 24) | ((uint32_t)(g & 0xFF) << 16) | ((uint32_t)(b & 0xFF) << 8) | (uint32_t)(a & 0xFF);
    win->framebuffer[y * win->width + x] = c;
}

static inline int64_t vela__rt__gui_canvas_pixel_r(int64_t handle, int64_t x, int64_t y) {
    vela__rt__gui_window* win = vela__rt__gui_window_get(handle);
    if (!win || x < 0 || x >= win->width || y < 0 || y >= win->height) return 0;
    return (int64_t)((win->framebuffer[y * win->width + x] >> 24) & 0xFF);
}

static inline int64_t vela__rt__gui_canvas_pixel_g(int64_t handle, int64_t x, int64_t y) {
    vela__rt__gui_window* win = vela__rt__gui_window_get(handle);
    if (!win || x < 0 || x >= win->width || y < 0 || y >= win->height) return 0;
    return (int64_t)((win->framebuffer[y * win->width + x] >> 16) & 0xFF);
}

static inline int64_t vela__rt__gui_canvas_pixel_b(int64_t handle, int64_t x, int64_t y) {
    vela__rt__gui_window* win = vela__rt__gui_window_get(handle);
    if (!win || x < 0 || x >= win->width || y < 0 || y >= win->height) return 0;
    return (int64_t)((win->framebuffer[y * win->width + x] >> 8) & 0xFF);
}

static inline int64_t vela__rt__gui_canvas_pixel_a(int64_t handle, int64_t x, int64_t y) {
    vela__rt__gui_window* win = vela__rt__gui_window_get(handle);
    if (!win || x < 0 || x >= win->width || y < 0 || y >= win->height) return 0;
    return (int64_t)(win->framebuffer[y * win->width + x] & 0xFF);
}

static inline void vela__rt__gui_canvas_fill_rect(int64_t handle, int64_t rx, int64_t ry, int64_t rw, int64_t rh, int64_t r, int64_t g, int64_t b, int64_t a) {
    vela__rt__gui_window* win = vela__rt__gui_window_get(handle);
    if (!win || rw <= 0 || rh <= 0) return;
    int64_t x0 = rx < 0 ? 0 : rx;
    int64_t y0 = ry < 0 ? 0 : ry;
    int64_t x1 = (rx + rw > win->width) ? win->width : (rx + rw);
    int64_t y1 = (ry + rh > win->height) ? win->height : (ry + rh);
    if (x0 >= x1 || y0 >= y1) return;

    uint32_t c = ((uint32_t)(r & 0xFF) << 24) | ((uint32_t)(g & 0xFF) << 16) | ((uint32_t)(b & 0xFF) << 8) | (uint32_t)(a & 0xFF);
    for (int64_t y = y0; y < y1; y++) {
        uint32_t* row = &win->framebuffer[y * win->width + x0];
        for (int64_t x = x0; x < x1; x++) {
            *row++ = c;
        }
    }
}

static inline void vela__rt__gui_canvas_draw_rect(int64_t handle, int64_t rx, int64_t ry, int64_t rw, int64_t rh, int64_t r, int64_t g, int64_t b, int64_t a) {
    if (rw <= 0 || rh <= 0) return;
    vela__rt__gui_canvas_fill_rect(handle, rx, ry, rw, 1, r, g, b, a);
    vela__rt__gui_canvas_fill_rect(handle, rx, ry + rh - 1, rw, 1, r, g, b, a);
    vela__rt__gui_canvas_fill_rect(handle, rx, ry, 1, rh, r, g, b, a);
    vela__rt__gui_canvas_fill_rect(handle, rx + rw - 1, ry, 1, rh, r, g, b, a);
}

static inline void vela__rt__gui_canvas_draw_line(int64_t handle, int64_t x0, int64_t y0, int64_t x1, int64_t y1, int64_t r, int64_t g, int64_t b, int64_t a) {
    int64_t dx = x1 > x0 ? (x1 - x0) : (x0 - x1);
    int64_t sx = x0 < x1 ? 1 : -1;
    int64_t dy = -(y1 > y0 ? (y1 - y0) : (y0 - y1));
    int64_t sy = y0 < y1 ? 1 : -1;
    int64_t err = dx + dy;

    while (1) {
        vela__rt__gui_canvas_draw_pixel(handle, x0, y0, r, g, b, a);
        if (x0 == x1 && y0 == y1) break;
        int64_t e2 = 2 * err;
        if (e2 >= dy) {
            err += dy;
            x0 += sx;
        }
        if (e2 <= dx) {
            err += dx;
            y0 += sy;
        }
    }
}

static inline void vela__rt__gui_canvas_draw_text(int64_t handle, int64_t x, int64_t y, vela__rt__text text, int64_t r, int64_t g, int64_t b, int64_t a) {
    vela__rt__gui_window* win = vela__rt__gui_window_get(handle);
    if (!win || text.len <= 0) return;

    int64_t cur_x = x;
    int64_t cur_y = y;

    for (int64_t i = 0; i < text.len; i++) {
        uint8_t ch = (uint8_t)text.bytes[i];
        if (ch == '\n') {
            cur_x = x;
            cur_y += 10;
            continue;
        }
        if (ch < 32 || ch > 127) ch = '?';
        const uint8_t* glyph = vela__rt__gui_font[ch - 32];
        for (int row = 0; row < 8; row++) {
            uint8_t bits = glyph[row];
            for (int col = 0; col < 8; col++) {
                if (bits & (0x80 >> col)) {
                    vela__rt__gui_canvas_draw_pixel(handle, cur_x + col, cur_y + row, r, g, b, a);
                }
            }
        }
        cur_x += 8;
    }
}

static inline vela__rt__text vela__rt__gui_canvas_export_ppm(int64_t handle, vela__rt__region* into) {
    vela__rt__gui_window* win = vela__rt__gui_window_get(handle);
    if (!win || win->width <= 0 || win->height <= 0) {
        return (vela__rt__text){ "", 0 };
    }
    char header[64];
    int header_len = snprintf(header, sizeof(header), "P6\n%ld %ld\n255\n", (long)win->width, (long)win->height);
    if (header_len <= 0) return (vela__rt__text){ "", 0 };

    size_t pixel_bytes = (size_t)(win->width * win->height * 3);
    size_t total_len = (size_t)header_len + pixel_bytes;
    char* buf = (char*)vela__rt__region_alloc(into, total_len, 1);
    memcpy(buf, header, (size_t)header_len);

    char* ptr = buf + header_len;
    size_t count = (size_t)(win->width * win->height);
    for (size_t i = 0; i < count; i++) {
        uint32_t c = win->framebuffer[i];
        *ptr++ = (char)((c >> 24) & 0xFF); /* R */
        *ptr++ = (char)((c >> 16) & 0xFF); /* G */
        *ptr++ = (char)((c >> 8) & 0xFF);  /* B */
    }
    return (vela__rt__text){ .bytes = buf, .len = (int64_t)total_len };
}
#endif

#if VELA_RT_NEED_SCHED
/* ========================================================================= */
/* Channels & Thread-Safe Ownership-Transfer Queues                          */
/* ========================================================================= */

typedef int64_t vela__chan_t;

/* ========================================================================= */
/* M:N Task Scheduler & Worker Pool                                          */
/* ========================================================================= */

typedef struct vela__rt__sched_task {
    void (*fn)(void* arg);
    void* arg;
    struct vela__rt__sched_task* next;
} vela__rt__sched_task;

enum { VELA__RT__SCHED_FREE_CAP = 256 };

typedef struct vela__rt__sched_pool {
    bool initialized;
    bool running;
    size_t max_threads;
    size_t num_threads;
    size_t busy_workers;
    size_t queued;
    size_t extra_helpers;
    size_t free_count;
    pthread_t workers[32];
    vela__rt__sched_task* head;
    vela__rt__sched_task* tail;
    vela__rt__sched_task* free_list;
    pthread_mutex_t lock;
    pthread_cond_t work_cond;
    pthread_cond_t helper_cond;
} vela__rt__sched_pool;

static vela__rt__sched_pool vela__rt__global_sched_pool = {
    false, false, 0, 0, 0, 0, 0, 0, { 0 }, NULL, NULL, NULL,
    PTHREAD_MUTEX_INITIALIZER, PTHREAD_COND_INITIALIZER, PTHREAD_COND_INITIALIZER
};

static _Thread_local int64_t vela__rt__current_commitment = 0;

static inline vela__rt__sched_task* vela__rt__sched_pop_locked(void) {
    vela__rt__sched_task* task = vela__rt__global_sched_pool.head;
    if (task != NULL) {
        vela__rt__global_sched_pool.head = task->next;
        if (vela__rt__global_sched_pool.head == NULL) {
            vela__rt__global_sched_pool.tail = NULL;
        }
        vela__rt__global_sched_pool.queued--;
    }
    return task;
}

static inline void vela__rt__sched_recycle_locked(vela__rt__sched_task* task) {
    if (vela__rt__global_sched_pool.running && vela__rt__global_sched_pool.free_count < VELA__RT__SCHED_FREE_CAP) {
        task->next = vela__rt__global_sched_pool.free_list;
        vela__rt__global_sched_pool.free_list = task;
        vela__rt__global_sched_pool.free_count++;
    } else {
        free(task);
    }
}

static inline void* vela__rt__sched_helper(void* arg);
static inline void* vela__rt__sched_worker(void* arg);

static inline void vela__rt__sched_wake_or_spawn_locked(void) {
    /* Spawn pool workers lazily up to max_threads so low-concurrency apps avoid
       idle OS threads; once the pool is saturated, spawn bounded detached helpers
       so nested blocking waits execute on their own stack without deadlock. */
    if (vela__rt__global_sched_pool.head == NULL) {
        return;
    }
    size_t needed = vela__rt__global_sched_pool.busy_workers + vela__rt__global_sched_pool.queued;
    if (vela__rt__global_sched_pool.running
        && needed > vela__rt__global_sched_pool.num_threads
        && vela__rt__global_sched_pool.num_threads < vela__rt__global_sched_pool.max_threads) {
        pthread_t worker;
        if (pthread_create(&worker, NULL, vela__rt__sched_worker, NULL) == 0) {
            vela__rt__global_sched_pool.workers[vela__rt__global_sched_pool.num_threads++] = worker;
            return;
        }
    }
    if (vela__rt__global_sched_pool.busy_workers >= vela__rt__global_sched_pool.num_threads
        && vela__rt__global_sched_pool.extra_helpers < 128) {
        pthread_t helper;
        vela__rt__global_sched_pool.extra_helpers++;
        if (pthread_create(&helper, NULL, vela__rt__sched_helper, NULL) == 0) {
            pthread_detach(helper);
            return;
        }
        vela__rt__global_sched_pool.extra_helpers--;
    }
    pthread_cond_signal(&vela__rt__global_sched_pool.work_cond);
}

static inline void vela__rt__sched_ensure_progress(void) {
    pthread_mutex_lock(&vela__rt__global_sched_pool.lock);
    vela__rt__sched_wake_or_spawn_locked();
    pthread_mutex_unlock(&vela__rt__global_sched_pool.lock);
}

static inline void* vela__rt__sched_helper(void* arg) {
    (void)arg;
    vela__rt__sched_task* done = NULL;
    for (;;) {
        pthread_mutex_lock(&vela__rt__global_sched_pool.lock);
        if (done != NULL) {
            vela__rt__sched_recycle_locked(done);
            done = NULL;
        }
        vela__rt__sched_task* task = vela__rt__sched_pop_locked();
        if (task == NULL) {
            vela__rt__global_sched_pool.extra_helpers--;
            pthread_cond_broadcast(&vela__rt__global_sched_pool.helper_cond);
            pthread_mutex_unlock(&vela__rt__global_sched_pool.lock);
            break;
        }
        pthread_mutex_unlock(&vela__rt__global_sched_pool.lock);
        task->fn(task->arg);
        done = task;
    }
    return NULL;
}

static inline void* vela__rt__sched_worker(void* arg) {
    (void)arg;
    vela__rt__sched_task* done = NULL;
    while (1) {
        pthread_mutex_lock(&vela__rt__global_sched_pool.lock);
        if (done != NULL) {
            vela__rt__global_sched_pool.busy_workers--;
            vela__rt__sched_recycle_locked(done);
            done = NULL;
        }
        while (vela__rt__global_sched_pool.running && vela__rt__global_sched_pool.head == NULL) {
            pthread_cond_wait(&vela__rt__global_sched_pool.work_cond, &vela__rt__global_sched_pool.lock);
        }
        if (!vela__rt__global_sched_pool.running && vela__rt__global_sched_pool.head == NULL) {
            pthread_mutex_unlock(&vela__rt__global_sched_pool.lock);
            break;
        }
        vela__rt__sched_task* task = vela__rt__sched_pop_locked();
        if (task != NULL) {
            vela__rt__global_sched_pool.busy_workers++;
        }
        pthread_mutex_unlock(&vela__rt__global_sched_pool.lock);

        if (task != NULL) {
            task->fn(task->arg);
            done = task;
        }
    }
    return NULL;
}

static inline void vela__rt__sched_init_if_needed(void) {
    if (!vela__rt__global_sched_pool.initialized) {
        vela__rt__global_sched_pool.running = true;
        size_t count = 4;
#if defined(_SC_NPROCESSORS_ONLN)
        long nprocs = sysconf(_SC_NPROCESSORS_ONLN);
        if (nprocs > 0) {
            count = nprocs < 32 ? (size_t)nprocs : 32;
        }
#endif
        vela__rt__global_sched_pool.max_threads = count;
        vela__rt__global_sched_pool.initialized = true;
    }
}

static inline void vela__rt__sched_submit(void (*fn)(void* arg), void* arg) {
    if (fn == NULL) return;
    pthread_mutex_lock(&vela__rt__global_sched_pool.lock);
    vela__rt__sched_init_if_needed();
    vela__rt__sched_task* task = vela__rt__global_sched_pool.free_list;
    if (task != NULL) {
        vela__rt__global_sched_pool.free_list = task->next;
        vela__rt__global_sched_pool.free_count--;
    } else {
        task = (vela__rt__sched_task*)malloc(sizeof(vela__rt__sched_task));
        if (task == NULL) {
            pthread_mutex_unlock(&vela__rt__global_sched_pool.lock);
            vela__rt__out_of_memory();
        }
    }
    task->fn = fn;
    task->arg = arg;
    task->next = NULL;
    if (vela__rt__global_sched_pool.tail == NULL) {
        vela__rt__global_sched_pool.head = task;
        vela__rt__global_sched_pool.tail = task;
    } else {
        vela__rt__global_sched_pool.tail->next = task;
        vela__rt__global_sched_pool.tail = task;
    }
    vela__rt__global_sched_pool.queued++;
    vela__rt__sched_wake_or_spawn_locked();
    pthread_mutex_unlock(&vela__rt__global_sched_pool.lock);
}

typedef struct vela__rt__select_waiter {
    pthread_mutex_t lock;
    pthread_cond_t cond;
    bool signaled;
} vela__rt__select_waiter;

typedef struct vela__rt__select_node {
    vela__rt__select_waiter* waiter;
    struct vela__rt__select_node* next;
} vela__rt__select_node;

typedef struct vela__rt__chan_slot vela__rt__chan_slot;

typedef struct vela__rt__chan {
    /* Read-mostly ring config shared by producers and consumers. */
    uint8_t* buffer;
    _Atomic size_t* cell_seq;
    size_t cap;
    size_t item_size;
    /* Each lookup pins the slot it came from; chan_destroy marks the slot
       closed against new lookups, clears it, and waits for every pin before
       freeing this struct, so copied handles never race with reclamation. */
    vela__rt__chan_slot* slot;
    /* Explicit 64-byte spacers prevent false sharing across hot atomic groups
       even when malloc returns only 16-byte alignment. */
    uint8_t pad_enqueue[64];
    _Atomic size_t enqueue_pos;
    uint8_t pad_dequeue[64];
    _Atomic size_t dequeue_pos;
    uint8_t pad_wake[64];
    /* High bits gate closing/closed; low bits count active senders so a
       normal close drains them before announcing CLOSED to receivers. */
    _Atomic uint32_t gate;
    _Atomic uint32_t data_epoch;
    _Atomic uint32_t space_epoch;
    _Atomic uint32_t data_waiters;
    _Atomic uint32_t space_waiters;
    uint8_t pad_cold[64];
    pthread_mutex_t lock;
    pthread_cond_t not_empty;
    pthread_cond_t not_full;
    pthread_cond_t done_cond;
    bool is_commitment;
    bool worker_done;
    bool region_spliced;
    _Atomic bool cancelled;
    vela__rt__region worker_region;
    vela__rt__region* target_region;
    int64_t upstream_commit;
    void (*on_message)(void* ctx);
    void* actor_ctx;
    bool scheduled;
    _Atomic bool actor_attached;
    vela__rt__select_node* waiters;
    _Atomic(vela__rt__select_node*) waiters_head;
} vela__rt__chan;

#define VELA__RT__CHAN_GATE_CLOSING ((uint32_t)1u << 31)
#define VELA__RT__CHAN_GATE_CLOSED ((uint32_t)1u << 30)
#define VELA__RT__CHAN_GATE_SENDERS (VELA__RT__CHAN_GATE_CLOSED - 1u)

/* Slot lookup state: high bit = destroy in progress, low bits = active pins.
   Readers only increment through a CAS that observes the destroy bit clear;
   once destroy sets the bit no new pin can begin, so it can drain to zero
   without racing arrivals and then safely clear the writer bit for reuse. */
#define VELA__RT__CHAN_SLOT_DESTROYING ((uintptr_t)1 << (sizeof(uintptr_t) * 8 - 1))

struct vela__rt__chan_slot {
    _Atomic(vela__rt__chan*) chan;
    _Atomic uint32_t generation;
    _Atomic uintptr_t pins;
    size_t next_free;
};

#define VELA__RT__CHAN_PAGE_SLOTS 256u
#define VELA__RT__CHAN_PAGE_COUNT 4096u
#define VELA__RT__CHAN_SLOT_COUNT ((size_t)VELA__RT__CHAN_PAGE_SLOTS * (size_t)VELA__RT__CHAN_PAGE_COUNT)

typedef struct vela__rt__chan_table {
    size_t next_page;
    size_t free_head;
    pthread_mutex_t lock;
} vela__rt__chan_table;

/* The page directory is static so lookups never race with its allocation. */
static _Atomic(vela__rt__chan_slot*) vela__rt__global_chan_pages[VELA__RT__CHAN_PAGE_COUNT];

static vela__rt__chan_table vela__rt__global_chan_table = {
    0, (size_t)-1, PTHREAD_MUTEX_INITIALIZER
};

static inline vela__rt__chan_slot* vela__rt__chan_slot_at(size_t index) {
    if (index >= VELA__RT__CHAN_SLOT_COUNT) return NULL;
    vela__rt__chan_slot* page = atomic_load_explicit(
        &vela__rt__global_chan_pages[index / VELA__RT__CHAN_PAGE_SLOTS],
        memory_order_acquire
    );
    if (page == NULL) return NULL;
    return &page[index % VELA__RT__CHAN_PAGE_SLOTS];
}

/* Caller holds the table lock and the free list is empty. */
static inline void vela__rt__chan_add_page_locked(void) {
    if (vela__rt__global_chan_table.next_page >= VELA__RT__CHAN_PAGE_COUNT) {
        vela__rt__out_of_memory();
    }
    size_t page_index = vela__rt__global_chan_table.next_page;
    vela__rt__chan_slot* page = (vela__rt__chan_slot*)malloc(
        VELA__RT__CHAN_PAGE_SLOTS * sizeof(vela__rt__chan_slot)
    );
    if (page == NULL) {
        vela__rt__out_of_memory();
    }
    size_t base = page_index * VELA__RT__CHAN_PAGE_SLOTS;
    for (size_t i = 0; i < VELA__RT__CHAN_PAGE_SLOTS; i++) {
        atomic_init(&page[i].chan, NULL);
        atomic_init(&page[i].generation, 0);
        atomic_init(&page[i].pins, VELA__RT__CHAN_SLOT_DESTROYING);
        page[i].next_free = i + 1 < VELA__RT__CHAN_PAGE_SLOTS ? base + i + 1 : vela__rt__global_chan_table.free_head;
    }
    vela__rt__global_chan_table.free_head = base;
    atomic_store_explicit(
        &vela__rt__global_chan_pages[page_index], page, memory_order_release
    );
    vela__rt__global_chan_table.next_page++;
}

/* Returns the channel for a handle with a lookup pin held, or NULL when the
   handle is stale (its channel was destroyed). Every caller must drop the
   pin with vela__rt__chan_unpin once it is done with the pointer. */
static inline vela__rt__chan* vela__rt__chan_of(int64_t handle) {
    if (handle <= 0) return NULL;
    uint64_t raw = (uint64_t)handle;
    size_t index = (size_t)(uint32_t)raw;
    uint32_t generation = (uint32_t)(raw >> 32);
    if (generation == 0u || generation > 0x7fffffffu) return NULL;
    vela__rt__chan_slot* slot = vela__rt__chan_slot_at(index);
    if (slot == NULL) return NULL;
    for (;;) {
        uintptr_t pins = atomic_load_explicit(&slot->pins, memory_order_acquire);
        if (pins & VELA__RT__CHAN_SLOT_DESTROYING) return NULL;
        if (atomic_compare_exchange_weak_explicit(
                &slot->pins, &pins, pins + 1,
                memory_order_acq_rel, memory_order_acquire)) {
            break;
        }
    }
    vela__rt__chan* chan = atomic_load_explicit(&slot->chan, memory_order_acquire);
    uint32_t slot_generation = atomic_load_explicit(&slot->generation, memory_order_acquire);
    if (chan == NULL || slot_generation != generation) {
        atomic_fetch_sub_explicit(&slot->pins, 1, memory_order_release);
        return NULL;
    }
    return chan;
}

static inline void vela__rt__chan_unpin(vela__rt__chan* chan) {
    atomic_fetch_sub_explicit(&chan->slot->pins, 1, memory_order_release);
}

static inline void vela__rt__chan_wake_waiters_locked(vela__rt__chan* chan) {
    for (vela__rt__select_node* n = chan->waiters; n != NULL; n = n->next) {
        pthread_mutex_lock(&n->waiter->lock);
        n->waiter->signaled = true;
        pthread_cond_signal(&n->waiter->cond);
        pthread_mutex_unlock(&n->waiter->lock);
    }
}

static inline void vela__rt__chan_cpu_relax(void) {
#if defined(__x86_64__) || defined(__i386__)
    __asm__ __volatile__("pause" ::: "memory");
#elif defined(__aarch64__) || defined(__arm__)
    __asm__ __volatile__("yield" ::: "memory");
#else
    atomic_signal_fence(memory_order_seq_cst);
#endif
}

/* Spin long enough to bridge a tight token handoff without parking the
   thread, while yielding periodically so oversubscribed hosts stay fair. */
#define VELA__RT__CHAN_SPIN_INITIAL 256u
#define VELA__RT__CHAN_SPIN_MAX 512u
#define VELA__RT__CHAN_SPIN_YIELD_MASK 15u

static inline void vela__rt__chan_spin_step(unsigned i) {
    vela__rt__chan_cpu_relax();
    if ((i & VELA__RT__CHAN_SPIN_YIELD_MASK) == VELA__RT__CHAN_SPIN_YIELD_MASK) {
        sched_yield();
    }
}

#if VELA_RT_HAVE_FUTEX
static inline void vela__rt__chan_futex_wait(_Atomic uint32_t* word, uint32_t expected) {
    (void)syscall(
        SYS_futex, (uint32_t*)word, FUTEX_WAIT_PRIVATE, (int)expected, NULL, NULL, 0
    );
}

static inline void vela__rt__chan_futex_wake(_Atomic uint32_t* word, int count) {
    (void)syscall(
        SYS_futex, (uint32_t*)word, FUTEX_WAKE_PRIVATE, count, NULL, NULL, 0
    );
}
#endif

static inline bool vela__rt__chan_send_enter(vela__rt__chan* chan) {
    for (;;) {
        uint32_t gate = atomic_load_explicit(&chan->gate, memory_order_acquire);
        if (gate & (VELA__RT__CHAN_GATE_CLOSING | VELA__RT__CHAN_GATE_CLOSED)) {
            return false;
        }
        if (atomic_compare_exchange_weak_explicit(
                &chan->gate, &gate, gate + 1,
                memory_order_acq_rel, memory_order_acquire)) {
            return true;
        }
    }
}

static inline void vela__rt__chan_send_leave(vela__rt__chan* chan) {
    atomic_fetch_sub_explicit(&chan->gate, 1, memory_order_release);
}

static inline bool vela__rt__chan_is_closed(vela__rt__chan* chan) {
    uint32_t gate = atomic_load_explicit(&chan->gate, memory_order_acquire);
    return (gate & VELA__RT__CHAN_GATE_CLOSED) != 0;
}

static inline bool vela__rt__chan_ring_empty(vela__rt__chan* chan) {
    size_t enq = atomic_load_explicit(&chan->enqueue_pos, memory_order_acquire);
    size_t deq = atomic_load_explicit(&chan->dequeue_pos, memory_order_acquire);
    return enq == deq;
}

/* Per-cell sequence values alternate 2*pos (free for producer) and 2*pos+1
   (full for consumer), then advance by 2*cap when a consumer frees the cell.
   That separates the producer and consumer states even when cap == 1. */
static inline bool vela__rt__chan_ring_try_push(vela__rt__chan* chan, const void* item) {
    size_t pos = atomic_load_explicit(&chan->enqueue_pos, memory_order_relaxed);
    for (;;) {
        size_t idx = pos % chan->cap;
        _Atomic size_t* cell = &chan->cell_seq[idx];
        size_t seq = atomic_load_explicit(cell, memory_order_acquire);
        size_t expected = pos * 2;
        intptr_t dif = (intptr_t)(seq - expected);
        if (dif == 0) {
            if (atomic_compare_exchange_weak_explicit(
                    &chan->enqueue_pos, &pos, pos + 1,
                    memory_order_relaxed, memory_order_relaxed)) {
                memcpy(chan->buffer + idx * chan->item_size, item, chan->item_size);
                atomic_store_explicit(cell, expected + 1, memory_order_release);
                return true;
            }
        } else if (dif < 0) {
            return false;
        } else {
            pos = atomic_load_explicit(&chan->enqueue_pos, memory_order_relaxed);
        }
    }
}

static inline bool vela__rt__chan_ring_try_pop(vela__rt__chan* chan, void* out_item) {
    size_t pos = atomic_load_explicit(&chan->dequeue_pos, memory_order_relaxed);
    for (;;) {
        size_t idx = pos % chan->cap;
        _Atomic size_t* cell = &chan->cell_seq[idx];
        size_t seq = atomic_load_explicit(cell, memory_order_acquire);
        size_t expected = pos * 2 + 1;
        intptr_t dif = (intptr_t)(seq - expected);
        if (dif == 0) {
            if (atomic_compare_exchange_weak_explicit(
                    &chan->dequeue_pos, &pos, pos + 1,
                    memory_order_seq_cst, memory_order_relaxed)) {
                if (out_item != NULL) {
                    memcpy(out_item, chan->buffer + idx * chan->item_size, chan->item_size);
                }
                atomic_store_explicit(
                    cell, expected + chan->cap * 2 - 1, memory_order_release
                );
                return true;
            }
        } else if (dif < 0) {
            return false;
        } else {
            pos = atomic_load_explicit(&chan->dequeue_pos, memory_order_relaxed);
        }
    }
}

static inline void vela__rt__chan_notify_data(vela__rt__chan* chan, bool wake_all) {
    atomic_thread_fence(memory_order_seq_cst);
    if (atomic_load_explicit(&chan->data_waiters, memory_order_seq_cst) > 0) {
#if VELA_RT_HAVE_FUTEX
        atomic_fetch_add_explicit(&chan->data_epoch, 1, memory_order_seq_cst);
        vela__rt__chan_futex_wake(&chan->data_epoch, wake_all ? 0x7fffffff : 1);
#else
        pthread_mutex_lock(&chan->lock);
        atomic_fetch_add_explicit(&chan->data_epoch, 1, memory_order_seq_cst);
        if (wake_all) {
            pthread_cond_broadcast(&chan->not_empty);
        } else {
            pthread_cond_signal(&chan->not_empty);
        }
        pthread_mutex_unlock(&chan->lock);
#endif
    }
    if (atomic_load_explicit(&chan->waiters_head, memory_order_seq_cst) != NULL) {
        pthread_mutex_lock(&chan->lock);
        vela__rt__chan_wake_waiters_locked(chan);
        pthread_mutex_unlock(&chan->lock);
    }
}

static inline void vela__rt__chan_notify_space(vela__rt__chan* chan, bool wake_all) {
    atomic_thread_fence(memory_order_seq_cst);
    if (atomic_load_explicit(&chan->space_waiters, memory_order_seq_cst) > 0) {
#if VELA_RT_HAVE_FUTEX
        atomic_fetch_add_explicit(&chan->space_epoch, 1, memory_order_seq_cst);
        vela__rt__chan_futex_wake(&chan->space_epoch, wake_all ? 0x7fffffff : 1);
#else
        pthread_mutex_lock(&chan->lock);
        atomic_fetch_add_explicit(&chan->space_epoch, 1, memory_order_seq_cst);
        if (wake_all) {
            pthread_cond_broadcast(&chan->not_full);
        } else {
            pthread_cond_signal(&chan->not_full);
        }
        pthread_mutex_unlock(&chan->lock);
#endif
    }
    if (atomic_load_explicit(&chan->waiters_head, memory_order_seq_cst) != NULL) {
        pthread_mutex_lock(&chan->lock);
        vela__rt__chan_wake_waiters_locked(chan);
        pthread_mutex_unlock(&chan->lock);
    }
}

static inline void vela__rt__chan_notify_actor(vela__rt__chan* chan) {
    if (!atomic_load_explicit(&chan->actor_attached, memory_order_acquire)) return;
    void (*fn)(void*) = NULL;
    void* ctx = NULL;
    bool submit = false;
    pthread_mutex_lock(&chan->lock);
    if (chan->on_message != NULL && !chan->scheduled) {
        chan->scheduled = true;
        fn = chan->on_message;
        ctx = chan->actor_ctx;
        submit = true;
    }
    pthread_mutex_unlock(&chan->lock);
    if (submit) {
        vela__rt__sched_submit(fn, ctx);
    }
}

static inline void vela__rt__chan_after_push(vela__rt__chan* chan) {
    vela__rt__chan_notify_data(chan, false);
    vela__rt__chan_notify_actor(chan);
}

static inline void vela__rt__chan_after_pop(vela__rt__chan* chan) {
    vela__rt__chan_notify_space(chan, false);
}

/* Keep generation in 1..INT32_MAX so signed int64_t handles stay positive. */
static inline uint32_t vela__rt__chan_next_gen(uint32_t g) {
    uint32_t next = (g + 1u) & 0x7fffffffu;
    return next == 0u ? 1u : next;
}

static inline int64_t vela__rt__chan_new(int64_t cap_in, int64_t item_size_in) {
    size_t cap = cap_in > 0 ? (size_t)cap_in : 1;
    size_t item_size = item_size_in > 0 ? (size_t)item_size_in : 1;
    if (cap > SIZE_MAX / item_size || cap > SIZE_MAX / sizeof(_Atomic size_t)) {
        vela__rt__out_of_memory();
    }
    vela__rt__chan* chan = (vela__rt__chan*)malloc(sizeof(vela__rt__chan));
    if (chan == NULL) {
        vela__rt__out_of_memory();
    }
    chan->buffer = (uint8_t*)malloc(cap * item_size);
    if (chan->buffer == NULL) {
        free(chan);
        vela__rt__out_of_memory();
    }
    chan->cell_seq = (_Atomic size_t*)malloc(cap * sizeof(_Atomic size_t));
    if (chan->cell_seq == NULL) {
        free(chan->buffer);
        free(chan);
        vela__rt__out_of_memory();
    }
    for (size_t i = 0; i < cap; i++) {
        atomic_init(&chan->cell_seq[i], i * 2);
    }
    chan->cap = cap;
    chan->item_size = item_size;
    atomic_init(&chan->enqueue_pos, 0);
    atomic_init(&chan->dequeue_pos, 0);
    atomic_init(&chan->gate, 0);
    atomic_init(&chan->data_epoch, 0);
    atomic_init(&chan->space_epoch, 0);
    atomic_init(&chan->data_waiters, 0);
    atomic_init(&chan->space_waiters, 0);
    chan->is_commitment = false;
    chan->worker_done = false;
    chan->region_spliced = false;
    atomic_init(&chan->cancelled, false);
    chan->worker_region = (vela__rt__region)VELA__RT__REGION_EMPTY;
    chan->worker_region.spliceable = true;
    chan->target_region = NULL;
    chan->upstream_commit = 0;
    chan->on_message = NULL;
    chan->actor_ctx = NULL;
    chan->scheduled = false;
    atomic_init(&chan->actor_attached, false);
    chan->waiters = NULL;
    atomic_init(&chan->waiters_head, NULL);
    chan->slot = NULL;
    pthread_mutex_init(&chan->lock, NULL);
    pthread_cond_init(&chan->not_empty, NULL);
    pthread_cond_init(&chan->not_full, NULL);
    pthread_cond_init(&chan->done_cond, NULL);

    pthread_mutex_lock(&vela__rt__global_chan_table.lock);
    if (vela__rt__global_chan_table.free_head == (size_t)-1) {
        vela__rt__chan_add_page_locked();
    }
    size_t index = vela__rt__global_chan_table.free_head;
    vela__rt__chan_slot* slot = vela__rt__chan_slot_at(index);
    if (slot == NULL) {
        pthread_mutex_unlock(&vela__rt__global_chan_table.lock);
        vela__rt__out_of_memory();
    }
    vela__rt__global_chan_table.free_head = slot->next_free;
    slot->next_free = (size_t)-1;
    uint32_t generation = vela__rt__chan_next_gen(
        atomic_load_explicit(&slot->generation, memory_order_relaxed)
    );
    atomic_store_explicit(&slot->generation, generation, memory_order_relaxed);
    chan->slot = slot;
    atomic_store_explicit(&slot->chan, chan, memory_order_release);
    atomic_store_explicit(&slot->pins, 0, memory_order_release);
    int64_t handle = (int64_t)(((uint64_t)generation << 32) | (uint64_t)index);
    pthread_mutex_unlock(&vela__rt__global_chan_table.lock);
    return handle;
}

/* Frees a channel: its slot is cleared first so new lookups fail at once, the
   blocked senders and receivers are woken (they hold pins and exit false), and
   then every in-flight operation is waited out before the memory goes. Handles
   copied anywhere either pin before the clearing or fail the generation check
   after it — no use-after-free either way. Destroying twice is a no-op. */
static inline void vela__rt__chan_destroy(int64_t handle) {
    if (handle <= 0) return;
    uint64_t raw = (uint64_t)handle;
    size_t index = (size_t)(uint32_t)raw;
    uint32_t generation = (uint32_t)(raw >> 32);
    if (generation == 0u || generation > 0x7fffffffu) return;
    vela__rt__chan_slot* slot = vela__rt__chan_slot_at(index);
    if (slot == NULL) return;
    vela__rt__chan* chan = NULL;
    pthread_mutex_lock(&vela__rt__global_chan_table.lock);
    if (atomic_load_explicit(&slot->generation, memory_order_relaxed) == generation) {
        chan = atomic_load_explicit(&slot->chan, memory_order_relaxed);
        if (chan != NULL) {
            uintptr_t old_pins = atomic_fetch_or_explicit(
                &slot->pins, VELA__RT__CHAN_SLOT_DESTROYING, memory_order_acq_rel
            );
            if (old_pins & VELA__RT__CHAN_SLOT_DESTROYING) {
                chan = NULL;
            } else {
                atomic_store_explicit(&slot->chan, NULL, memory_order_release);
                atomic_store_explicit(
                    &slot->generation, vela__rt__chan_next_gen(generation), memory_order_release
                );
            }
        }
    }
    pthread_mutex_unlock(&vela__rt__global_chan_table.lock);
    if (chan == NULL) return;
    atomic_fetch_or_explicit(
        &chan->gate,
        VELA__RT__CHAN_GATE_CLOSING | VELA__RT__CHAN_GATE_CLOSED,
        memory_order_seq_cst
    );
    vela__rt__chan_notify_space(chan, true);
    vela__rt__chan_notify_data(chan, true);
    pthread_mutex_lock(&chan->lock);
    chan->on_message = NULL;
    atomic_store_explicit(&chan->actor_attached, false, memory_order_release);
    pthread_cond_broadcast(&chan->not_empty);
    pthread_cond_broadcast(&chan->not_full);
    pthread_cond_broadcast(&chan->done_cond);
    vela__rt__chan_wake_waiters_locked(chan);
    pthread_mutex_unlock(&chan->lock);
    for (;;) {
        uintptr_t pins = atomic_load_explicit(&slot->pins, memory_order_acquire);
        if ((pins & ~VELA__RT__CHAN_SLOT_DESTROYING) == 0) break;
        sched_yield();
    }
    pthread_cond_destroy(&chan->not_empty);
    pthread_cond_destroy(&chan->not_full);
    pthread_cond_destroy(&chan->done_cond);
    pthread_mutex_destroy(&chan->lock);
    free(chan->cell_seq);
    free(chan->buffer);
    free(chan);
    pthread_mutex_lock(&vela__rt__global_chan_table.lock);
    slot->next_free = vela__rt__global_chan_table.free_head;
    vela__rt__global_chan_table.free_head = index;
    pthread_mutex_unlock(&vela__rt__global_chan_table.lock);
}

static inline void vela__rt__chan_attach_actor(int64_t handle, void (*on_message)(void* ctx), void* actor_ctx) {
    vela__rt__chan* chan = vela__rt__chan_of(handle);
    if (chan == NULL) return;
    pthread_mutex_lock(&chan->lock);
    chan->on_message = on_message;
    chan->actor_ctx = actor_ctx;
    chan->scheduled = false;
    atomic_store_explicit(&chan->actor_attached, true, memory_order_release);
    pthread_mutex_unlock(&chan->lock);
    vela__rt__chan_unpin(chan);
}

/* Returns 1 to resubmit, 2 when closed and drained, 0 when parked. */
static inline int vela__rt__chan_actor_park(vela__rt__chan* chan) {
    pthread_mutex_lock(&chan->lock);
    if (!vela__rt__chan_ring_empty(chan)) {
        pthread_mutex_unlock(&chan->lock);
        return 1;
    }
    if (vela__rt__chan_is_closed(chan)) {
        pthread_mutex_unlock(&chan->lock);
        return 2;
    }
    chan->scheduled = false;
    pthread_mutex_unlock(&chan->lock);
    return 0;
}

static inline bool vela__rt__chan_pop_drained(vela__rt__chan* chan) {
    if (chan->is_commitment) return false;
    if (!(atomic_load_explicit(&chan->gate, memory_order_seq_cst) & VELA__RT__CHAN_GATE_CLOSED)) {
        return false;
    }
    size_t enq = atomic_load_explicit(&chan->enqueue_pos, memory_order_seq_cst);
    size_t deq = atomic_load_explicit(&chan->dequeue_pos, memory_order_seq_cst);
    return enq == deq;
}

#if !VELA_RT_HAVE_FUTEX
static inline void vela__rt__chan_wait_cond(
    vela__rt__chan* chan,
    _Atomic uint32_t* epoch,
    uint32_t seen,
    pthread_cond_t* cond
) {
    pthread_mutex_lock(&chan->lock);
    while (atomic_load_explicit(epoch, memory_order_acquire) == seen) {
        pthread_cond_wait(cond, &chan->lock);
    }
    pthread_mutex_unlock(&chan->lock);
}
#endif

static inline bool vela__rt__chan_send(int64_t handle, const void* item) {
    vela__rt__chan* chan = vela__rt__chan_of(handle);
    if (chan == NULL) return false;
    if (!vela__rt__chan_send_enter(chan)) {
        vela__rt__chan_unpin(chan);
        return false;
    }
    bool sent = false;
    unsigned spin = VELA__RT__CHAN_SPIN_INITIAL;
    for (;;) {
        if (vela__rt__chan_ring_try_push(chan, item)) {
            sent = true;
            break;
        }
        uint32_t gate = atomic_load_explicit(&chan->gate, memory_order_seq_cst);
        if (gate & (VELA__RT__CHAN_GATE_CLOSING | VELA__RT__CHAN_GATE_CLOSED)) break;
        uint32_t seen = atomic_load_explicit(&chan->space_epoch, memory_order_seq_cst);
        bool pushed = false;
        for (unsigned i = 0; i < spin; i++) {
            vela__rt__chan_spin_step(i);
            if (vela__rt__chan_ring_try_push(chan, item)) {
                pushed = true;
                break;
            }
            gate = atomic_load_explicit(&chan->gate, memory_order_acquire);
            if (gate & (VELA__RT__CHAN_GATE_CLOSING | VELA__RT__CHAN_GATE_CLOSED)) break;
            if (atomic_load_explicit(&chan->space_epoch, memory_order_acquire) != seen) break;
        }
        if (pushed) {
            sent = true;
            break;
        }
        gate = atomic_load_explicit(&chan->gate, memory_order_seq_cst);
        if (gate & (VELA__RT__CHAN_GATE_CLOSING | VELA__RT__CHAN_GATE_CLOSED)) break;
        if (atomic_load_explicit(&chan->space_epoch, memory_order_seq_cst) != seen) {
            if (spin < VELA__RT__CHAN_SPIN_MAX) spin *= 2;
            continue;
        }
        atomic_fetch_add_explicit(&chan->space_waiters, 1, memory_order_seq_cst);
        if (vela__rt__chan_ring_try_push(chan, item)) {
            atomic_fetch_sub_explicit(&chan->space_waiters, 1, memory_order_relaxed);
            sent = true;
            break;
        }
        gate = atomic_load_explicit(&chan->gate, memory_order_seq_cst);
        if (gate & (VELA__RT__CHAN_GATE_CLOSING | VELA__RT__CHAN_GATE_CLOSED)) {
            atomic_fetch_sub_explicit(&chan->space_waiters, 1, memory_order_relaxed);
            break;
        }
        if (atomic_load_explicit(&chan->space_epoch, memory_order_seq_cst) != seen) {
            atomic_fetch_sub_explicit(&chan->space_waiters, 1, memory_order_relaxed);
            if (spin < VELA__RT__CHAN_SPIN_MAX) spin *= 2;
            continue;
        }
#if VELA_RT_HAVE_FUTEX
        vela__rt__chan_futex_wait(&chan->space_epoch, seen);
#else
        vela__rt__chan_wait_cond(chan, &chan->space_epoch, seen, &chan->not_full);
#endif
        atomic_fetch_sub_explicit(&chan->space_waiters, 1, memory_order_relaxed);
        if (spin < VELA__RT__CHAN_SPIN_MAX) spin *= 2;
    }
    vela__rt__chan_send_leave(chan);
    if (sent) {
        vela__rt__chan_after_push(chan);
    }
    vela__rt__chan_unpin(chan);
    return sent;
}

static inline bool vela__rt__chan_recv_wait(
    vela__rt__chan* chan,
    void* out_item,
    bool* out_drained
) {
    unsigned spin = VELA__RT__CHAN_SPIN_INITIAL;
    for (;;) {
        if (vela__rt__chan_ring_try_pop(chan, out_item)) {
            *out_drained = vela__rt__chan_pop_drained(chan);
            return true;
        }
        uint32_t gate = atomic_load_explicit(&chan->gate, memory_order_seq_cst);
        if (gate & VELA__RT__CHAN_GATE_CLOSED) {
            if (vela__rt__chan_ring_try_pop(chan, out_item)) {
                *out_drained = vela__rt__chan_pop_drained(chan);
                return true;
            }
            *out_drained = false;
            return false;
        }
        uint32_t seen = atomic_load_explicit(&chan->data_epoch, memory_order_seq_cst);
        bool popped = false;
        for (unsigned i = 0; i < spin; i++) {
            vela__rt__chan_spin_step(i);
            if (vela__rt__chan_ring_try_pop(chan, out_item)) {
                popped = true;
                break;
            }
            gate = atomic_load_explicit(&chan->gate, memory_order_acquire);
            if (gate & VELA__RT__CHAN_GATE_CLOSED) break;
            if (atomic_load_explicit(&chan->data_epoch, memory_order_acquire) != seen) break;
        }
        if (popped) {
            *out_drained = vela__rt__chan_pop_drained(chan);
            return true;
        }
        gate = atomic_load_explicit(&chan->gate, memory_order_seq_cst);
        if (gate & VELA__RT__CHAN_GATE_CLOSED) continue;
        if (atomic_load_explicit(&chan->data_epoch, memory_order_seq_cst) != seen) {
            if (spin < VELA__RT__CHAN_SPIN_MAX) spin *= 2;
            continue;
        }
        atomic_fetch_add_explicit(&chan->data_waiters, 1, memory_order_seq_cst);
        if (vela__rt__chan_ring_try_pop(chan, out_item)) {
            atomic_fetch_sub_explicit(&chan->data_waiters, 1, memory_order_relaxed);
            *out_drained = vela__rt__chan_pop_drained(chan);
            return true;
        }
        gate = atomic_load_explicit(&chan->gate, memory_order_seq_cst);
        if (gate & VELA__RT__CHAN_GATE_CLOSED) {
            atomic_fetch_sub_explicit(&chan->data_waiters, 1, memory_order_relaxed);
            continue;
        }
        if (atomic_load_explicit(&chan->data_epoch, memory_order_seq_cst) != seen) {
            atomic_fetch_sub_explicit(&chan->data_waiters, 1, memory_order_relaxed);
            if (spin < VELA__RT__CHAN_SPIN_MAX) spin *= 2;
            continue;
        }
#if VELA_RT_HAVE_FUTEX
        vela__rt__chan_futex_wait(&chan->data_epoch, seen);
#else
        vela__rt__chan_wait_cond(chan, &chan->data_epoch, seen, &chan->not_empty);
#endif
        atomic_fetch_sub_explicit(&chan->data_waiters, 1, memory_order_relaxed);
        if (spin < VELA__RT__CHAN_SPIN_MAX) spin *= 2;
    }
}

static inline bool vela__rt__chan_recv(int64_t handle, void* out_item) {
    vela__rt__chan* chan = vela__rt__chan_of(handle);
    if (chan == NULL) return false;
    bool drained = false;
    bool got = vela__rt__chan_recv_wait(chan, out_item, &drained);
    if (got) {
        vela__rt__chan_after_pop(chan);
    }
    vela__rt__chan_unpin(chan);
    if (drained) {
        vela__rt__chan_destroy(handle);
    }
    return got;
}

static inline bool vela__rt__chan_try_recv(int64_t handle, void* out_item) {
    vela__rt__chan* chan = vela__rt__chan_of(handle);
    if (chan == NULL) return false;
    bool got = vela__rt__chan_ring_try_pop(chan, out_item);
    bool drained = got && vela__rt__chan_pop_drained(chan);
    if (got) {
        vela__rt__chan_after_pop(chan);
    }
    vela__rt__chan_unpin(chan);
    if (drained) {
        vela__rt__chan_destroy(handle);
    }
    return got;
}

/* Non-blocking stop-channel poll: returns true if a signal arrived or the channel is closed and drained. */
static inline bool vela__rt__web_stop_poll(int64_t handle) {
    vela__rt__chan* chan = vela__rt__chan_of(handle);
    if (chan == NULL) return true;
    int64_t item = 0;
    bool got = vela__rt__chan_ring_try_pop(chan, &item);
    bool closed_empty = !got && vela__rt__chan_is_closed(chan) && vela__rt__chan_ring_empty(chan);
    bool drained = got && vela__rt__chan_pop_drained(chan);
    if (got) {
        vela__rt__chan_after_pop(chan);
    }
    vela__rt__chan_unpin(chan);
    if (drained) {
        vela__rt__chan_destroy(handle);
    }
    return got || closed_empty;
}

static inline void vela__rt__chan_close(int64_t handle) {
    vela__rt__chan* chan = vela__rt__chan_of(handle);
    if (chan == NULL) return;
    uint32_t old = atomic_fetch_or_explicit(
        &chan->gate, VELA__RT__CHAN_GATE_CLOSING, memory_order_seq_cst
    );
    if (!(old & (VELA__RT__CHAN_GATE_CLOSING | VELA__RT__CHAN_GATE_CLOSED))) {
        vela__rt__chan_notify_space(chan, true);
        while ((atomic_load_explicit(&chan->gate, memory_order_acquire)
                & VELA__RT__CHAN_GATE_SENDERS) != 0) {
            sched_yield();
        }
        atomic_fetch_or_explicit(
            &chan->gate, VELA__RT__CHAN_GATE_CLOSED, memory_order_seq_cst
        );
        vela__rt__chan_notify_data(chan, true);
        vela__rt__chan_notify_actor(chan);
    } else {
        while (!(atomic_load_explicit(&chan->gate, memory_order_acquire)
                 & VELA__RT__CHAN_GATE_CLOSED)) {
            sched_yield();
        }
    }
    size_t enq = atomic_load_explicit(&chan->enqueue_pos, memory_order_seq_cst);
    size_t deq = atomic_load_explicit(&chan->dequeue_pos, memory_order_seq_cst);
    bool empty = enq == deq;
    vela__rt__chan_unpin(chan);
    if (empty) {
        vela__rt__chan_destroy(handle);
    }
}

typedef enum vela__rt__select_op {
    VELA__RT__SELECT_RECV = 0,
    VELA__RT__SELECT_RECV_NONE = 1,
    VELA__RT__SELECT_SEND = 2
} vela__rt__select_op;

typedef struct vela__rt__select_arm {
    int64_t handle;
    vela__rt__select_op op;
    void* item_ptr;
} vela__rt__select_arm;

#define VELA__RT__SELECT_TIMEOUT (-1)
#define VELA__RT__SELECT_OTHERWISE (-2)
#define VELA__RT__SELECT_ALL_CLOSED (-3)
#define VELA__RT__SELECT_STACK_CAP 16

static _Atomic size_t vela__rt__select_rr = 0;

static inline bool vela__rt__select_try_arm(
    vela__rt__chan* chan,
    const vela__rt__select_arm* arm,
    bool* out_closed,
    bool* out_drained
) {
    *out_closed = false;
    *out_drained = false;
    if (chan == NULL) {
        *out_closed = true;
        return arm->op == VELA__RT__SELECT_RECV_NONE;
    }
    switch (arm->op) {
        case VELA__RT__SELECT_RECV: {
            bool commitment = chan->is_commitment;
            if (commitment) {
                pthread_mutex_lock(&chan->lock);
            }
            bool popped = vela__rt__chan_ring_try_pop(chan, arm->item_ptr);
            if (popped) {
                *out_drained = vela__rt__chan_pop_drained(chan);
                if (commitment && !chan->region_spliced) {
                    vela__rt__region_splice(chan->target_region, &chan->worker_region);
                    chan->region_spliced = true;
                }
            }
            if (commitment) {
                pthread_mutex_unlock(&chan->lock);
            }
            if (popped) {
                vela__rt__chan_after_pop(chan);
                return true;
            }
            if (vela__rt__chan_is_closed(chan)) {
                /* Re-check once after observing CLOSED so a concurrent send+close never drops a queued item. */
                if (commitment) {
                    pthread_mutex_lock(&chan->lock);
                }
                popped = vela__rt__chan_ring_try_pop(chan, arm->item_ptr);
                if (popped) {
                    *out_drained = vela__rt__chan_pop_drained(chan);
                    if (commitment && !chan->region_spliced) {
                        vela__rt__region_splice(chan->target_region, &chan->worker_region);
                        chan->region_spliced = true;
                    }
                }
                if (commitment) {
                    pthread_mutex_unlock(&chan->lock);
                }
                if (popped) {
                    vela__rt__chan_after_pop(chan);
                    return true;
                }
                *out_closed = true;
            }
            return false;
        }
        case VELA__RT__SELECT_RECV_NONE:
            return vela__rt__chan_is_closed(chan) && vela__rt__chan_ring_empty(chan);
        case VELA__RT__SELECT_SEND:
            if (vela__rt__chan_is_closed(chan)) {
                *out_closed = true;
                return false;
            }
            if (!vela__rt__chan_send_enter(chan)) {
                uint32_t gate = atomic_load_explicit(&chan->gate, memory_order_acquire);
                if (gate & (VELA__RT__CHAN_GATE_CLOSING | VELA__RT__CHAN_GATE_CLOSED)) {
                    *out_closed = true;
                }
                return false;
            }
            bool pushed = vela__rt__chan_ring_try_push(chan, arm->item_ptr);
            vela__rt__chan_send_leave(chan);
            if (pushed) {
                vela__rt__chan_after_push(chan);
                return true;
            }
            return false;
    }
    return false;
}

static inline int64_t vela__rt__select_probe_all(
    const vela__rt__select_arm* arms,
    vela__rt__chan* const* pins,
    size_t arm_count,
    size_t start,
    size_t* out_active,
    int64_t* out_destroy_handle
) {
    size_t active = 0;
    for (size_t k = 0; k < arm_count; k++) {
        size_t idx = (start + k) % arm_count;
        bool closed = false;
        bool drained = false;
        if (vela__rt__select_try_arm(pins[idx], &arms[idx], &closed, &drained)) {
            if (drained) {
                *out_destroy_handle = arms[idx].handle;
            }
            return (int64_t)idx;
        }
        if (!closed) {
            active++;
        }
    }
    *out_active = active;
    return -1;
}

static inline void vela__rt__select_add_ms(struct timespec* ts, int64_t timeout_ms) {
    if (timeout_ms <= 0) return;
    int64_t sec = timeout_ms / 1000;
    int64_t nsec = (timeout_ms % 1000) * 1000000L;
    ts->tv_sec += (time_t)sec;
    ts->tv_nsec += (long)nsec;
    if (ts->tv_nsec >= 1000000000L) {
        ts->tv_sec += 1;
        ts->tv_nsec -= 1000000000L;
    }
}

static inline bool vela__rt__select_deadline_passed(clockid_t clk, const struct timespec* deadline) {
    struct timespec now;
    if (clock_gettime(clk, &now) != 0) return false;
    return now.tv_sec > deadline->tv_sec
        || (now.tv_sec == deadline->tv_sec && now.tv_nsec >= deadline->tv_nsec);
}

static inline void vela__rt__select_init_waiter(vela__rt__select_waiter* w, bool timed, clockid_t* out_clk) {
    pthread_mutex_init(&w->lock, NULL);
    w->signaled = false;
    *out_clk = CLOCK_REALTIME;
#if defined(CLOCK_MONOTONIC) && defined(_POSIX_CLOCK_SELECTION) && (_POSIX_CLOCK_SELECTION > 0) && !defined(__APPLE__)
    if (timed) {
        pthread_condattr_t attr;
        if (pthread_condattr_init(&attr) == 0) {
            if (pthread_condattr_setclock(&attr, CLOCK_MONOTONIC) == 0
                && pthread_cond_init(&w->cond, &attr) == 0) {
                pthread_condattr_destroy(&attr);
                *out_clk = CLOCK_MONOTONIC;
                return;
            }
            pthread_condattr_destroy(&attr);
        }
    }
#else
    (void)timed;
#endif
    pthread_cond_init(&w->cond, NULL);
}

static inline void vela__rt__select_unsubscribe(
    vela__rt__chan* const* unique_chans,
    vela__rt__select_node* nodes,
    size_t unique_count
) {
    for (size_t i = 0; i < unique_count; i++) {
        vela__rt__chan* chan = unique_chans[i];
        pthread_mutex_lock(&chan->lock);
        vela__rt__select_node** cur = &chan->waiters;
        while (*cur != NULL) {
            if (*cur == &nodes[i]) {
                *cur = nodes[i].next;
                break;
            }
            cur = &(*cur)->next;
        }
        atomic_store_explicit(&chan->waiters_head, chan->waiters, memory_order_seq_cst);
        pthread_mutex_unlock(&chan->lock);
    }
}

static inline int64_t vela__rt__chan_select(
    const vela__rt__select_arm* arms,
    size_t arm_count,
    bool has_otherwise,
    bool has_timeout,
    int64_t timeout_ms
) {
    if (arm_count == 0) {
        if (has_otherwise) return VELA__RT__SELECT_OTHERWISE;
        if (has_timeout) {
            if (timeout_ms > 0) {
                struct timespec req;
                req.tv_sec = (time_t)(timeout_ms / 1000);
                req.tv_nsec = (long)((timeout_ms % 1000) * 1000000L);
                while (nanosleep(&req, &req) == -1 && errno == EINTR) {
                }
            }
            return VELA__RT__SELECT_TIMEOUT;
        }
        return VELA__RT__SELECT_ALL_CLOSED;
    }

    vela__rt__chan* stack_pins[VELA__RT__SELECT_STACK_CAP];
    vela__rt__chan* stack_unique[VELA__RT__SELECT_STACK_CAP];
    vela__rt__select_node stack_nodes[VELA__RT__SELECT_STACK_CAP];

    vela__rt__chan** pins = stack_pins;
    vela__rt__chan** unique_chans = stack_unique;
    vela__rt__select_node* nodes = stack_nodes;
    if (arm_count > VELA__RT__SELECT_STACK_CAP) {
        pins = (vela__rt__chan**)malloc(arm_count * sizeof(vela__rt__chan*));
        unique_chans = (vela__rt__chan**)malloc(arm_count * sizeof(vela__rt__chan*));
        nodes = (vela__rt__select_node*)malloc(arm_count * sizeof(vela__rt__select_node));
        if (pins == NULL || unique_chans == NULL || nodes == NULL) {
            free(pins);
            free(unique_chans);
            free(nodes);
            vela__rt__out_of_memory();
        }
    }

    /* Pin each distinct live channel once (deduplicated) so chan_destroy waits
       for us and unpin cannot undercount/double-drop when arms share a handle. */
    size_t unique_count = 0;
    for (size_t i = 0; i < arm_count; i++) {
        vela__rt__chan* existing = NULL;
        for (size_t j = 0; j < i; j++) {
            if (arms[j].handle == arms[i].handle) {
                existing = pins[j];
                break;
            }
        }
        if (existing != NULL) {
            pins[i] = existing;
        } else {
            pins[i] = vela__rt__chan_of(arms[i].handle);
            if (pins[i] != NULL) {
                unique_chans[unique_count++] = pins[i];
            }
        }
    }

    size_t rr = atomic_fetch_add_explicit(&vela__rt__select_rr, 1, memory_order_relaxed);
    size_t active = 0;
    int64_t destroy_handle = 0;
    int64_t winner = vela__rt__select_probe_all(arms, pins, arm_count, rr % arm_count, &active, &destroy_handle);

    if (winner >= 0) {
        goto cleanup_pins;
    }
    if (has_otherwise) {
        winner = VELA__RT__SELECT_OTHERWISE;
        goto cleanup_pins;
    }
    if (has_timeout && timeout_ms <= 0) {
        winner = VELA__RT__SELECT_TIMEOUT;
        goto cleanup_pins;
    }
    if (active == 0 && !has_timeout) {
        winner = VELA__RT__SELECT_ALL_CLOSED;
        goto cleanup_pins;
    }

    vela__rt__select_waiter waiter;
    clockid_t clk = CLOCK_REALTIME;
    vela__rt__select_init_waiter(&waiter, has_timeout, &clk);
    struct timespec deadline;
    if (has_timeout) {
        clock_gettime(clk, &deadline);
        vela__rt__select_add_ms(&deadline, timeout_ms);
    }

    for (size_t i = 0; i < unique_count; i++) {
        nodes[i].waiter = &waiter;
        pthread_mutex_lock(&unique_chans[i]->lock);
        nodes[i].next = unique_chans[i]->waiters;
        unique_chans[i]->waiters = &nodes[i];
        atomic_store_explicit(
            &unique_chans[i]->waiters_head, unique_chans[i]->waiters, memory_order_seq_cst
        );
        pthread_mutex_unlock(&unique_chans[i]->lock);
    }
    atomic_thread_fence(memory_order_seq_cst);

    for (;;) {
        pthread_mutex_lock(&waiter.lock);
        waiter.signaled = false;
        pthread_mutex_unlock(&waiter.lock);

        rr++;
        winner = vela__rt__select_probe_all(arms, pins, arm_count, rr % arm_count, &active, &destroy_handle);
        if (winner >= 0) {
            break;
        }
        if (active == 0 && !has_timeout) {
            winner = VELA__RT__SELECT_ALL_CLOSED;
            break;
        }
        if (has_timeout && vela__rt__select_deadline_passed(clk, &deadline)) {
            winner = VELA__RT__SELECT_TIMEOUT;
            break;
        }

        bool has_commitment = false;
        for (size_t i = 0; i < unique_count; i++) {
            if (unique_chans[i]->is_commitment) {
                has_commitment = true;
                break;
            }
        }
        if (has_commitment) {
            vela__rt__sched_ensure_progress();
        }

        bool timed_out = false;
        pthread_mutex_lock(&waiter.lock);
        while (!waiter.signaled) {
            if (has_timeout) {
                int rc = pthread_cond_timedwait(&waiter.cond, &waiter.lock, &deadline);
                if (rc == ETIMEDOUT) {
                    timed_out = true;
                    break;
                }
            } else {
                pthread_cond_wait(&waiter.cond, &waiter.lock);
            }
        }
        pthread_mutex_unlock(&waiter.lock);

        if (timed_out) {
            /* Final non-blocking check avoids losing a simultaneous wakeup+timeout. */
            rr++;
            winner = vela__rt__select_probe_all(arms, pins, arm_count, rr % arm_count, &active, &destroy_handle);
            if (winner < 0) {
                winner = VELA__RT__SELECT_TIMEOUT;
            }
            break;
        }
    }

    vela__rt__select_unsubscribe(unique_chans, nodes, unique_count);
    pthread_cond_destroy(&waiter.cond);
    pthread_mutex_destroy(&waiter.lock);

cleanup_pins:
    for (size_t i = 0; i < unique_count; i++) {
        vela__rt__chan_unpin(unique_chans[i]);
    }
    if (arm_count > VELA__RT__SELECT_STACK_CAP) {
        free(pins);
        free(unique_chans);
        free(nodes);
    }
    if (destroy_handle > 0) {
        vela__rt__chan_destroy(destroy_handle);
    }
    return winner;
}

static inline int64_t vela__rt__chan_len(int64_t handle) {
    vela__rt__chan* chan = vela__rt__chan_of(handle);
    if (chan == NULL) return 0;
    size_t enq = atomic_load_explicit(&chan->enqueue_pos, memory_order_acquire);
    size_t deq = atomic_load_explicit(&chan->dequeue_pos, memory_order_acquire);
    int64_t len = enq >= deq ? (int64_t)(enq - deq) : 0;
    vela__rt__chan_unpin(chan);
    return len;
}

static inline int64_t vela__rt__chan_cap(int64_t handle) {
    vela__rt__chan* chan = vela__rt__chan_of(handle);
    if (chan == NULL) return 0;
    int64_t cap = (int64_t)chan->cap;
    vela__rt__chan_unpin(chan);
    return cap;
}

static inline int64_t vela__rt__commit_create(int64_t item_size) {
    int64_t handle = vela__rt__chan_new(1, item_size);
    vela__rt__chan* chan = vela__rt__chan_of(handle);
    if (chan != NULL) {
        chan->is_commitment = true;
        vela__rt__chan_unpin(chan);
    }
    return handle;
}

static inline void vela__rt__commit_set_target(int64_t handle, vela__rt__region* target) {
    vela__rt__chan* chan = vela__rt__chan_of(handle);
    if (chan == NULL) return;
    chan->target_region = target;
    vela__rt__chan_unpin(chan);
}

static inline void vela__rt__commit_set_upstream(int64_t handle, int64_t upstream) {
    vela__rt__chan* chan = vela__rt__chan_of(handle);
    if (chan == NULL) return;
    chan->upstream_commit = upstream;
    vela__rt__chan_unpin(chan);
}

static inline vela__rt__region* vela__rt__commit_worker_region_ptr(int64_t handle) {
    vela__rt__chan* chan = vela__rt__chan_of(handle);
    if (chan == NULL) return NULL;
    vela__rt__region* wr = &chan->worker_region;
    vela__rt__chan_unpin(chan);
    return wr;
}

static inline void vela__rt__commit_start(void (*fn)(void* arg), void* arg) {
    vela__rt__sched_submit(fn, arg);
}

static inline void vela__rt__commit_complete(int64_t handle, const void* item) {
    vela__rt__chan* chan = vela__rt__chan_of(handle);
    if (chan == NULL) return;
    if (item != NULL) {
        uint32_t gate = atomic_load_explicit(&chan->gate, memory_order_acquire);
        if (!(gate & (VELA__RT__CHAN_GATE_CLOSING | VELA__RT__CHAN_GATE_CLOSED))
            && vela__rt__chan_ring_empty(chan)) {
            (void)vela__rt__chan_ring_try_push(chan, item);
        }
    }
    pthread_mutex_lock(&chan->lock);
    atomic_fetch_or_explicit(
        &chan->gate,
        VELA__RT__CHAN_GATE_CLOSING | VELA__RT__CHAN_GATE_CLOSED,
        memory_order_seq_cst
    );
    chan->worker_done = true;
    pthread_cond_broadcast(&chan->not_empty);
    pthread_cond_broadcast(&chan->done_cond);
    pthread_mutex_unlock(&chan->lock);
    vela__rt__chan_notify_data(chan, true);
    vela__rt__chan_unpin(chan);
}

static inline void vela__rt__commit_wait_into(int64_t handle, void* out_item, vela__rt__region* override_dst) {
    vela__rt__chan* chan = vela__rt__chan_of(handle);
    if (chan == NULL) {
        vela__rt__int_trap("cannot await an invalid commitment", "<<-");
    }
    bool got = false;
    pthread_mutex_lock(&chan->lock);
    for (;;) {
        if (vela__rt__chan_ring_try_pop(chan, out_item)) {
            got = true;
            break;
        }
        if (vela__rt__chan_is_closed(chan)) break;
        pthread_mutex_unlock(&chan->lock);
        vela__rt__sched_ensure_progress();
        pthread_mutex_lock(&chan->lock);
        if (!vela__rt__chan_ring_try_pop(chan, out_item)) {
            if (vela__rt__chan_is_closed(chan)) break;
            pthread_cond_wait(&chan->not_empty, &chan->lock);
            continue;
        }
        got = true;
        break;
    }
    if (got && !chan->region_spliced) {
        vela__rt__region* dst = override_dst != NULL ? override_dst : chan->target_region;
        vela__rt__region_splice(dst, &chan->worker_region);
        chan->region_spliced = true;
    }
    pthread_mutex_unlock(&chan->lock);
    if (got) {
        vela__rt__chan_after_pop(chan);
    }
    vela__rt__chan_unpin(chan);
    if (!got) {
        vela__rt__int_trap("commitment was already consumed", "<<-");
    }
}

static inline void vela__rt__commit_wait(int64_t handle, void* out_item) {
    vela__rt__commit_wait_into(handle, out_item, NULL);
}

static inline bool vela__rt__commit_poll(int64_t handle, void* out_item) {
    vela__rt__chan* chan = vela__rt__chan_of(handle);
    if (chan == NULL) return false;
    bool got = false;
    pthread_mutex_lock(&chan->lock);
    if (vela__rt__chan_ring_try_pop(chan, out_item)) {
        if (!chan->region_spliced) {
            vela__rt__region_splice(chan->target_region, &chan->worker_region);
            chan->region_spliced = true;
        }
        got = true;
    }
    pthread_mutex_unlock(&chan->lock);
    if (got) {
        vela__rt__chan_after_pop(chan);
    }
    vela__rt__chan_unpin(chan);
    return got;
}

static inline void vela__rt__commit_cancel(int64_t handle) {
    int64_t cur = handle;
    for (int depth = 0; cur > 0 && depth < 64; depth++) {
        vela__rt__chan* chan = vela__rt__chan_of(cur);
        if (chan == NULL) break;
        atomic_store_explicit(&chan->cancelled, true, memory_order_seq_cst);
        int64_t up = chan->upstream_commit;
        vela__rt__chan_unpin(chan);
        cur = up;
    }
}

static inline bool vela__rt__commit_is_cancelled(void) {
    int64_t handle = vela__rt__current_commitment;
    if (handle <= 0) return false;
    vela__rt__chan* chan = vela__rt__chan_of(handle);
    if (chan == NULL) return false;
    bool cancelled = atomic_load_explicit(&chan->cancelled, memory_order_seq_cst);
    vela__rt__chan_unpin(chan);
    return cancelled;
}

static inline void vela__rt__commit_scope_cleanup(int64_t handle) {
    if (handle <= 0) return;
    vela__rt__chan* chan = vela__rt__chan_of(handle);
    if (chan != NULL) {
        atomic_store_explicit(&chan->cancelled, true, memory_order_seq_cst);
        pthread_mutex_lock(&chan->lock);
        while (!chan->worker_done) {
            pthread_mutex_unlock(&chan->lock);
            vela__rt__sched_ensure_progress();
            pthread_mutex_lock(&chan->lock);
            if (!chan->worker_done) {
                pthread_cond_wait(&chan->done_cond, &chan->lock);
            }
        }
        if (!chan->region_spliced) {
            vela__rt__region_free(&chan->worker_region);
            chan->region_spliced = true;
        }
        pthread_mutex_unlock(&chan->lock);
        vela__rt__chan_unpin(chan);
    }
    vela__rt__chan_destroy(handle);
}

typedef struct vela__rt__commit_scope {
    int64_t inline_handles[8];
    int64_t* heap_handles;
    size_t count;
    size_t cap;
} vela__rt__commit_scope;

static inline void vela__rt__commit_scope_push(vela__rt__commit_scope* scope, int64_t handle) {
    if (scope->count < 8 && scope->heap_handles == NULL) {
        scope->inline_handles[scope->count++] = handle;
        return;
    }
    if (scope->heap_handles == NULL) {
        size_t new_cap = 16;
        int64_t* arr = (int64_t*)malloc(new_cap * sizeof(int64_t));
        if (arr == NULL) vela__rt__out_of_memory();
        for (size_t i = 0; i < scope->count; i++) {
            arr[i] = scope->inline_handles[i];
        }
        scope->heap_handles = arr;
        scope->cap = new_cap;
    } else if (scope->count == scope->cap) {
        size_t new_cap = scope->cap * 2;
        int64_t* arr = (int64_t*)realloc(scope->heap_handles, new_cap * sizeof(int64_t));
        if (arr == NULL) vela__rt__out_of_memory();
        scope->heap_handles = arr;
        scope->cap = new_cap;
    }
    scope->heap_handles[scope->count++] = handle;
}

static inline void vela__rt__commit_scope_cleanup_all(vela__rt__commit_scope* scope) {
    size_t n = scope->count;
    const int64_t* items = scope->heap_handles != NULL ? scope->heap_handles : scope->inline_handles;
    /* Signal cancellation to all pending commitments before waiting/joining so
       siblings cancel concurrently rather than waiting one-by-one. */
    for (size_t i = n; i > 0; i--) {
        vela__rt__commit_cancel(items[i - 1]);
    }
    for (size_t i = n; i > 0; i--) {
        vela__rt__commit_scope_cleanup(items[i - 1]);
    }
    free(scope->heap_handles);
    scope->heap_handles = NULL;
    scope->count = 0;
    scope->cap = 0;
}

/* Stops the worker pool: running steps finish, parked workers wake and join.
   Called at the end of main so no thread outlives the program. */
static inline void vela__rt__sched_stop(void) {
    pthread_mutex_lock(&vela__rt__global_sched_pool.lock);
    vela__rt__global_sched_pool.running = false;
    pthread_cond_broadcast(&vela__rt__global_sched_pool.work_cond);
    size_t joined = 0;
    while (vela__rt__global_sched_pool.extra_helpers > 0
           || joined < vela__rt__global_sched_pool.num_threads) {
        if (vela__rt__global_sched_pool.extra_helpers > 0) {
            pthread_cond_wait(&vela__rt__global_sched_pool.helper_cond,
                              &vela__rt__global_sched_pool.lock);
            continue;
        }
        pthread_t w = vela__rt__global_sched_pool.workers[joined++];
        pthread_mutex_unlock(&vela__rt__global_sched_pool.lock);
        pthread_join(w, NULL);
        pthread_mutex_lock(&vela__rt__global_sched_pool.lock);
    }
    vela__rt__global_sched_pool.num_threads = 0;
    vela__rt__global_sched_pool.initialized = false;
    vela__rt__sched_task* free_node = vela__rt__global_sched_pool.free_list;
    vela__rt__global_sched_pool.free_list = NULL;
    vela__rt__global_sched_pool.free_count = 0;
    pthread_mutex_unlock(&vela__rt__global_sched_pool.lock);
    while (free_node != NULL) {
        vela__rt__sched_task* next = free_node->next;
        free(free_node);
        free_node = next;
    }
}
#endif

#endif


