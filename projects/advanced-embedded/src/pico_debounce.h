/**
 * @file    pico_debounce.h
 * @brief   Portable target contract: pico debounce.
 * @project Advanced Embedded Home Lab
 * @date    2026-12-02
 *
 * @details This module keeps portable logic separate from hardware access.
 */
#ifndef PICO_DEBOUNCE_H
#define PICO_DEBOUNCE_H
#include <stdbool.h>
#include <stdint.h>
typedef struct {
    bool stable;
    bool candidate;
    uint16_t samples;
} pico_debounce_t;
/**
 * @brief Pico debounce init.
 * @param state Input or state parameter.
 * @param initial Input or state parameter.
 * @return Status or validated result.
 * @note Pure logic; no peripheral access or blocking calls.
 */
void pico_debounce_init(pico_debounce_t *state, bool initial);
/**
 * @brief Pico debounce step.
 * @param state Input or state parameter.
 * @param raw Input or state parameter.
 * @param required_samples Input or state parameter.
 * @return Status or validated result.
 * @note Pure logic; no peripheral access or blocking calls.
 */
bool pico_debounce_step(pico_debounce_t *state, bool raw, uint16_t required_samples);
#endif
