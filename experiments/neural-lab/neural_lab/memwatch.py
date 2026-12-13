"""Process RSS sampler with a sampled limit. Long loops call guard.check()."""

import threading
import time

import psutil


class MemoryLimitExceeded(RuntimeError):
    pass


class MemoryGuard:
    """Context manager sampling this process (excluding children) RSS in a thread."""

    def __init__(self, limit_gb: float, interval: float = 0.1):
        self.limit = limit_gb * 2**30
        self.interval = interval
        self.peak = 0
        self.exceeded = False
        self._stop = threading.Event()
        self._proc = psutil.Process()
        self._t = threading.Thread(target=self._run, daemon=True)

    def _rss(self):
        try:
            return self._proc.memory_info().rss
        except psutil.Error:
            return 0

    def _run(self):
        while not self._stop.is_set():
            r = self._rss()
            self.peak = max(self.peak, r)
            if r > self.limit:
                self.exceeded = True
            time.sleep(self.interval)

    def check(self):
        self.peak = max(self.peak, self._rss())
        if self.exceeded or self._rss() > self.limit:
            self.exceeded = True
            raise MemoryLimitExceeded(
                f"RSS {self._rss()/2**30:.2f} GB exceeds limit {self.limit/2**30:.2f} GB"
            )

    def __enter__(self):
        self.peak = self._rss()
        self._t.start()
        return self

    def __exit__(self, *exc):
        self._stop.set()
        self._t.join(timeout=1)
        self.peak = max(self.peak, self._rss())
        return False

    @property
    def peak_gb(self):
        return round(self.peak / 2**30, 3)
