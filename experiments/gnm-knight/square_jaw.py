"""Square the fitted head: GNM-based jaw and chin sliders, solved so the jaw is as wide as in the picture."""
import numpy as np

SLIDERS = {"masculine": 0, "jawWidth": 7, "chinWidth": 9, "browRidge": 12}


def square(rest, human, h2g, project, corner_y, half_width, extra):
    """rest: head vertices upright. half_width: picture pixels at row corner_y. extra: fixed slider weights."""
    raw = np.frombuffer(open(human, "rb").read(), np.int16, 27 * 17821 * 3, 2621984).reshape(27, 17821, 3) * 4.6712604480408644e-07
    delta = {k: raw[i][h2g] for k, i in SLIDERS.items()}
    V = rest + sum(w * delta[k] for k, w in extra.items())

    def width(P):
        q = project(P)
        m = (np.abs(q[:, 1] - corner_y) < 9) & (P[:, 2] > 0.045)
        return np.ptp(q[m, 0]) / 2

    trials = np.linspace(-0.5, 2.0, 26)
    got = [width(V + w * delta["jawWidth"]) for w in trials]
    best = trials[int(np.argmin(np.abs(np.array(got) - half_width)))]
    out = V + best * delta["jawWidth"]
    print(f"jaw half width {width(rest):.0f} -> {width(out):.0f} px, picture {half_width}, slider {best:.1f}")
    return out
