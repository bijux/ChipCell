/* Host comparison harness for the supplied GPL-3.0-or-later source. */
#include <stdio.h>
#include <string.h>
#include "original/connection.h"

static void emit(connection_rx *rx, const uint8_t *payload, unsigned length, unsigned channel) {
    first_ul meta = {.sdu_bytes = length, .offset = 0, .lcid = channel};
    uint8_t mac[7] = {0};
    setup_complete complete = {0};
    memcpy(mac, payload, length);
    enum segment_result result = connection_push(rx, &meta, mac, &complete);
    unsigned visible = !rx->raw && result == SEG_COMPLETE ? complete.length : rx->bytes;
    printf("C %d %u %d %u", result, complete.length, complete.attach, visible);
    for (unsigned i = 0; i < visible; ++i) printf(" %02x", rx->data[i]);
    putchar('\n');
}

int main(void) {
    connection_rx raw = {.raw = true};
    const uint8_t a[] = {0x88, 0, 1, 2};
    const uint8_t gap[] = {0x98, 2, 3};
    const uint8_t end[] = {0x90, 1, 3};
    emit(&raw, a, sizeof a, 1);
    emit(&raw, a, sizeof a, 1);
    emit(&raw, gap, sizeof gap, 1);
    emit(&raw, end, sizeof end, 1);
    connection_rx plain = {0};
    const uint8_t invalid[] = {0xc0, 0, 1};
    emit(&plain, invalid, sizeof invalid, 1);
    const uint8_t encoded[] = {0x00, 0x20, 0x00, 0x1a, 0x0e, 0x82, 0x00, 0x02,
        0x42, 0x04, 0x20, 0x40, 0x00, 0x07, 0x55, 0x77, 0x98, 0, 0, 0, 0};
    for (unsigned offset = 0, sn = 0; offset < sizeof encoded; ++sn) {
        unsigned n = sizeof encoded - offset;
        if (n > 4) n = 4;
        uint8_t pdu[6] = {0x80 | (offset ? 0x10 : 0) | (offset + n < sizeof encoded ? 8 : 0), sn};
        memcpy(pdu + 2, encoded + offset, n);
        emit(&plain, pdu, n + 2, 1);
        offset += n;
    }
    connection_rx rejected = {0};
    uint8_t corrupt[sizeof encoded];
    memcpy(corrupt, encoded, sizeof encoded);
    corrupt[sizeof corrupt - 5] |= 1;
    for (unsigned offset = 0, sn = 0; offset < sizeof corrupt; ++sn) {
        unsigned n = sizeof corrupt - offset;
        if (n > 4) n = 4;
        uint8_t pdu[6] = {0x80 | (offset ? 0x10 : 0) | (offset + n < sizeof corrupt ? 8 : 0), sn};
        memcpy(pdu + 2, corrupt + offset, n);
        emit(&rejected, pdu, n + 2, 1);
        offset += n;
    }
    connection_rx poisoned = {.raw = true};
    const uint8_t valid[] = {0x80, 0, 9};
    emit(&poisoned, invalid, sizeof invalid, 2);
    emit(&poisoned, valid, sizeof valid, 1);
    connection_rx resumed = {.raw = true, .sn = 37};
    const uint8_t resumed_pdu[] = {0x80, 37, 9};
    emit(&resumed, resumed_pdu, sizeof resumed_pdu, 1);
    unsigned state = 0xa56b19d3u;
    for (unsigned i = 0; i < 5000; ++i) {
        uint8_t payload[6];
        for (unsigned j = 0; j < sizeof payload; ++j) {
            state = state * 1664525u + 1013904223u;
            payload[j] = state >> 24;
        }
        connection_rx sample = {.raw = true};
        emit(&sample, payload, 2 + i % 5, i % 3);
    }
    return ferror(stdout) ? 1 : 0;
}
