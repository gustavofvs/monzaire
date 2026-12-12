"""The few scipy.signal calls port_ac_bank.py makes: 2nd-order Butterworth biquads, lfilter, resample_poly."""
import math
import numpy as np


def _lp(wn):
    w = math.pi * wn; c = math.cos(w); al = math.sin(w) / (2 / math.sqrt(2))
    return np.array([(1 - c) / 2, 1 - c, (1 - c) / 2]), np.array([1 + al, -2 * c, 1 - al])


def _hp(wn):
    w = math.pi * wn; c = math.cos(w); al = math.sin(w) / (2 / math.sqrt(2))
    return np.array([(1 + c) / 2, -(1 + c), (1 + c) / 2]), np.array([1 + al, -2 * c, 1 - al])


def butter(n, wn, btype="low"):
    if btype in ("low", "lowpass"):
        b, a = _lp(wn)
    elif btype in ("high", "highpass"):
        b, a = _hp(wn)
    else:
        b1, a1 = _hp(wn[0]); b2, a2 = _lp(wn[1])
        b, a = np.convolve(b1, b2), np.convolve(a1, a2)
    return b / a[0], a / a[0]


def lfilter(b, a, x, axis=0):
    x = np.asarray(x, dtype=np.float64)
    moved = np.moveaxis(x, axis, 0)
    b = np.asarray(b, float) / a[0]; a = np.asarray(a, float) / a[0]
    k = max(len(a), len(b)); b = np.pad(b, (0, k - len(b))); a = np.pad(a, (0, k - len(a)))
    z = np.zeros((k - 1,) + moved.shape[1:])
    y = np.empty_like(moved)
    for i in range(moved.shape[0]):
        xi = moved[i]
        yi = b[0] * xi + (z[0] if k > 1 else 0)
        for j in range(1, k - 1):
            z[j - 1] = b[j] * xi - a[j] * yi + z[j]
        if k > 1:
            z[k - 2] = b[k - 1] * xi - a[k - 1] * yi
        y[i] = yi
    return np.moveaxis(y, 0, axis)


def resample_poly(x, up, down, axis=0):
    x = np.moveaxis(np.asarray(x, float), axis, 0)
    n = x.shape[0]; m = int(round(n * up / down))
    t = np.arange(m) * down / up
    out = np.stack([np.interp(t, np.arange(n), x[:, c]) for c in range(x.shape[1])], axis=1) if x.ndim > 1 else np.interp(t, np.arange(n), x)
    return np.moveaxis(out, 0, axis)
