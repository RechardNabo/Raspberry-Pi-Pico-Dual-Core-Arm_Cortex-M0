/**
 * @file    test_pico_debounce.c
 * @brief   Host unit tests: test pico debounce.
 * @project Advanced Embedded Home Lab
 * @date    2026-12-02
 *
 * @details This module keeps portable logic separate from hardware access.
 */
#include "unity.h"
#include "pico_debounce.h"
void setUp(void) {}
void tearDown(void) {}
void test_requires_consecutive_samples_and_filters_bounce(void) {
    pico_debounce_t state;
    pico_debounce_init(&state, false);
    TEST_ASSERT_FALSE(pico_debounce_step(&state, true, 3U));
    TEST_ASSERT_FALSE(pico_debounce_step(&state, false, 3U));
    TEST_ASSERT_FALSE(pico_debounce_step(&state, true, 3U));
    TEST_ASSERT_FALSE(pico_debounce_step(&state, true, 3U));
    TEST_ASSERT_TRUE(pico_debounce_step(&state, true, 3U));
}
void test_rejects_zero_threshold_and_null_state(void) {
    pico_debounce_t state;
    pico_debounce_init(&state, false);
    TEST_ASSERT_FALSE(pico_debounce_step(&state, true, 0U));
    TEST_ASSERT_FALSE(pico_debounce_step(0, true, 3U));
}
