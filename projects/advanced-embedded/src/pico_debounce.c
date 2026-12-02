/**
 * @file    pico_debounce.c
 * @brief   Portable target contract: pico debounce.
 * @project Advanced Embedded Home Lab
 * @date    2026-12-02
 *
 * @details This module keeps portable logic separate from hardware access.
 */
#include "pico_debounce.h"
void pico_debounce_init(pico_debounce_t *state, bool initial) {
    if (state == 0) {
        return;
    }
    state->stable = initial;
    state->candidate = initial;
    state->samples = 0U;
}
bool pico_debounce_step(pico_debounce_t *state, bool raw, uint16_t required_samples) {
    if ((state == 0) || (required_samples == 0U)) {
        return false;
    }
    if (raw == state->stable) {
        state->candidate = raw;
        state->samples = 0U;
        return state->stable;
    }
    if (raw != state->candidate) {
        state->candidate = raw;
        state->samples = 1U;
    } else if (state->samples < required_samples)
        state->samples++;
    if (state->samples >= required_samples) {
        state->stable = state->candidate;
        state->samples = 0U;
    }
    return state->stable;
}
