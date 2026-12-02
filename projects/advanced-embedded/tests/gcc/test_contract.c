/**
 * @file    test_contract.c
 * @brief   Host unit tests: test contract.
 * @project Advanced Embedded Home Lab
 * @date    2026-12-02
 *
 * @details This module keeps portable logic separate from hardware access.
 */
#include <assert.h>
#include "pico_debounce.h"
int main(void) {
    pico_debounce_t state;
    pico_debounce_init(&state, false);
    assert(!pico_debounce_step(&state, true, 3U));
    assert(!pico_debounce_step(&state, false, 3U));
    assert(!pico_debounce_step(&state, true, 3U));
    assert(!pico_debounce_step(&state, true, 3U));
    assert(pico_debounce_step(&state, true, 3U));
    assert(!pico_debounce_step(0, true, 3U));
    return 0;
}
