/* Comparison harness for the supplied GPL-3.0-or-later ChipCell source. */
#include <inttypes.h>
#include <stdio.h>
#include "original/rar.h"
#include "original/airtime.h"
#include "original/startup.h"
#include "original/fft128.h"

static boot_record record(void) {
    boot_record r = {.magic = BOOT_MAGIC, .khz = 2330000, .pci = 42, .rb = 25,
                     .ports = 1, .hz10 = -25, .spread10 = 10, .tx = -200};
    r.check = boot_check(&r);
    return r;
}

int main(void) {
    for (unsigned rapid = 0; rapid < 64; ++rapid) {
        for (unsigned ta = 0; ta <= 1282; ++ta) {
            unsigned id = (rapid * 1283 + ta) % 65523 + 1;
            uint8_t pdu[RAR_BYTES];
            if (!rar_prepare(pdu, rapid, ta, id)) return 1;
            printf("R ");
            for (unsigned i = 0; i < RAR_BYTES; ++i) printf("%02x", pdu[i]);
            putchar('\n');
        }
    }
    uint32_t state = 0x9e3779b9u;
    for (unsigned i = 0; i < 10000; ++i) {
        state = state * 1664525u + 1013904223u;
        uint32_t last = state;
        state = state * 1664525u + 1013904223u;
        uint32_t word = state;
        uint32_t window = state % 12000u;
        uint32_t end = air_deadline(last, window);
        printf("T %" PRIu32 " %" PRIu32 " %d\n", job_half(last, word), end,
               before_end(last, end));
    }
    for (unsigned i = 0; i < 6; ++i) {
        boot_record r = record();
        bool cold = false, restart = true, lab = true;
        if (i == 1) lab = false;
        if (i == 2) restart = false;
        if (i == 3) { cold = true; r.check ^= 1; }
        if (i == 4) { r.tx = 1; r.check = boot_check(&r); }
        if (i == 5) { r.rb = 0; r.check = boot_check(&r); }
        uint32_t check = boot_check(&r);
        int path = boot_take(&r, cold, restart, lab);
        printf("B %08" PRIx32 " %d %" PRIu32 "\n", check, path, r.magic);
    }
    iq input[128], output[128];
    for (int i = 0; i < 128; ++i) {
        input[i].r = (float)(i * 37 % 101 - 50) / 19.0f;
        input[i].i = (float)(i * 29 % 97 - 48) / 23.0f;
    }
    fft128_init();
    fft128(input, output);
    for (int i = 0; i < 128; ++i) printf("F %.9g %.9g\n", output[i].r, output[i].i);
    return ferror(stdout) ? 1 : 0;
}
