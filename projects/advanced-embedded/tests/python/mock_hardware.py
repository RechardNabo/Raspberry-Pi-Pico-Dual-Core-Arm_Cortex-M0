class MockPicoGpio:
    def __init__(self, initial, stable_samples):
        if stable_samples <= 0:
            raise ValueError("stable_samples must be positive")
        self.stable = bool(initial)
        self.candidate = self.stable
        self.samples = 0
        self.required = stable_samples

    def sample(self, raw):
        raw = bool(raw)
        if raw == self.stable:
            self.candidate, self.samples = raw, 0
            return self.stable
        if raw != self.candidate:
            self.candidate, self.samples = raw, 1
        else:
            self.samples += 1
        if self.samples >= self.required:
            self.stable, self.samples = self.candidate, 0
        return self.stable
