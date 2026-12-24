/* Comparison harness for the supplied GPL-3.0-or-later ChipCell source. */
#include <inttypes.h>
#include <stdio.h>
#include "original/rar.h"
#include "original/airtime.h"
#include "original/startup.h"
#include "original/fft128.h"
#include "original/local_dns.h"
#include "original/first_ul.h"
#include "original/holdover.h"

struct pbuf { unsigned len; void *payload; };
struct netif { int unused; };
static unsigned released;
static void pbuf_free(struct pbuf *p) { (void)p; ++released; }
#include "original/ip_filter.h"

static boot_record record(void) {
    boot_record r = {.magic = BOOT_MAGIC, .khz = 2330000, .pci = 42, .rb = 25,
                     .ports = 1, .hz10 = -25, .spread10 = 10, .tx = -200};
    r.check = boot_check(&r);
    return r;
}

static void emit_uplink(const uint8_t block[7]) {
    first_ul result = {0};
    int ok = first_ul_parse(block, &result);
    printf("U %d %u %u %u %u %u %u %u %u\n", ok, result.bsr, result.group,
           result.index, result.sdu_bytes, result.offset, result.lcid,
           result.first_amd, result.drb_bsr);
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
    const float scales[] = {0.000001f, 0.001f, 1.0f, 1000.0f, 1000000.0f};
    for (unsigned shape = 0; shape < 5; ++shape) {
        for (unsigned scale = 0; scale < sizeof scales / sizeof scales[0]; ++scale) {
            for (int i = 0; i < 128; ++i) {
                input[i].r = ((float)((i * 37 + (int)shape * 17) % 101 - 50) / 19.0f) * scales[scale];
                input[i].i = ((float)((i * 29 + (int)shape * 11) % 97 - 48) / 23.0f) * scales[scale];
            }
            fft128(input, output);
            for (int i = 0; i < 128; ++i) printf("F %.9g %.9g\n", output[i].r, output[i].i);
        }
    }
    static const uint8_t local[] = "\010chipcell\004test";
    static const uint8_t upper[] = "\010CHIPCELL\004TEST";
    static const uint8_t remote[] = "\007example\004test";
    for (unsigned case_id = 0; case_id < 6; ++case_id) {
        uint8_t message[80] = {0x12, 0x34, 1, 0, 0, 1};
        const uint8_t *name = case_id == 1 ? upper : case_id == 2 ? remote : local;
        unsigned name_len = case_id == 2 ? sizeof remote : sizeof local;
        memcpy(message + 12, name, name_len);
        unsigned length = 12 + name_len + 4;
        message[length - 3] = case_id == 3 ? 28 : 1;
        message[length - 1] = 1;
        if (case_id == 4) message[12] = 0xc0;
        uint8_t before[80];
        memcpy(before, message, sizeof message);
        unsigned result = local_answer(message, length, case_id == 5 ? length : sizeof message);
        printf("D %u %d", result, memcmp(before, message, sizeof message) != 0);
        for (unsigned i = 0; i < result; ++i) printf(" %02x", message[i]);
        putchar('\n');
    }
    const uint8_t uplink_examples[][7] = {
        {1, 0x80, 0, 0, 1, 2, 3},
        {0x3d, 31, 0x4a, 0, 0, 0, 0},
        {0x3e, 31, 0x82, 0xa0, 0, 0, 0},
        {0x21, 3, 31, 0x80, 0, 0, 0},
        {0xc1, 0, 0, 0, 0, 0, 0},
    };
    for (unsigned i = 0; i < sizeof uplink_examples / sizeof uplink_examples[0]; ++i)
        emit_uplink(uplink_examples[i]);
    state = 0x6d2b79f5u;
    for (unsigned i = 0; i < 10000; ++i) {
        uint8_t block[7];
        for (unsigned j = 0; j < sizeof block; ++j) {
            state = state * 1664525u + 1013904223u;
            block[j] = state >> 24;
        }
        emit_uplink(block);
    }
    for (unsigned case_id = 0; case_id < 11; ++case_id) {
        holdover h = {.version = 1, .center = RF_CENTER_HZ, .reserved = 0, .ref = record()};
        h.ref.hz10 = 0; h.ref.tx = 0;
        if (case_id == 1) h.version = 2;
        if (case_id == 2) h.center--;
        if (case_id == 3) h.reserved = UINT32_MAX;
        if (case_id == 4) h.ref.rb = 0;
        if (case_id == 5) h.ref.ports = 0;
        if (case_id == 7 || case_id == 8) { h.ref.hz10 = 186400 + (case_id == 8); h.ref.tx = 20000; }
        if (case_id == 9) { h.ref.hz10 = -186400; h.ref.tx = -20000; }
        if (case_id == 10) h.ref.khz = 2624600;
        h.ref.check = boot_check(&h.ref);
        if (case_id == 6) h.ref.check ^= 1;
        printf("H %d %" PRIu32 "\n", hold_valid(&h), h.ref.magic);
    }
    for (unsigned channel = 0; channel < 2; ++channel) {
        for (int i = -2000; i <= 2000; ++i) {
            holdover h = {.version = 1, .center = RF_CENTER_HZ, .reserved = 0, .ref = record()};
            h.ref.khz = channel ? 2624600 : 2330000;
            h.ref.hz10 = i * 100;
            h.ref.tx = (h.ref.hz10 / 2000) * 200;
            h.ref.check = boot_check(&h.ref);
            printf("H %d %" PRIu32 "\n", hold_valid(&h), h.ref.magic);
        }
    }
    state = 0x1234abcdu;
    for (unsigned i = 0; i < 10000; ++i) {
        uint8_t bytes[40];
        for (unsigned j = 0; j < sizeof bytes; ++j) {
            state = state * 1664525u + 1013904223u;
            bytes[j] = state >> 24;
        }
        if ((i & 1) == 0) { bytes[16] = 172; bytes[17] = 16; bytes[18] = 0; bytes[19] = 2; }
        unsigned length = i % 41;
        struct pbuf p = {.len = length, .payload = bytes};
        released = 0;
        int dropped = chipcell_filter(&p, NULL);
        printf("P %d %u\n", dropped, released);
    }
    return ferror(stdout) ? 1 : 0;
}
