from mock_hardware import MockPicoGpio

def test_gpio_switch_requires_stable_samples():
    gpio = MockPicoGpio(initial=False, stable_samples=3)
    assert not gpio.sample(True)
    assert not gpio.sample(False)
    assert not gpio.sample(True)
    assert not gpio.sample(True)
    assert gpio.sample(True)

def test_gpio_noise_does_not_toggle_stable_state():
    gpio = MockPicoGpio(initial=False, stable_samples=4)
    for raw in [True, False, True, False, True]:
        assert not gpio.sample(raw)
