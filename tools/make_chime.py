"""Makes the app's own gentle chime: two soft bell-like notes. No recording is used."""
import math, struct, sys, wave

RATE = 44100

def note(buf, start, freq, length, gain):
    for i in range(int(length * RATE)):
        t = i / RATE
        env = min(1.0, t / 0.012) * math.exp(-t * 3.2)
        s = math.sin(2 * math.pi * freq * t) + 0.28 * math.sin(2 * math.pi * freq * 2.01 * t) * math.exp(-t * 3)
        j = int(start * RATE) + i
        if j < len(buf):
            buf[j] += s * env * gain

def main(out):
    buf = [0.0] * int(2.2 * RATE)
    note(buf, 0.00, 659.25, 1.8, 0.34)
    note(buf, 0.36, 880.00, 1.8, 0.30)
    fade = int(0.15 * RATE)
    for i in range(fade):
        buf[-1 - i] *= i / fade
    with wave.open(out, "wb") as w:
        w.setnchannels(1)
        w.setsampwidth(2)
        w.setframerate(RATE)
        w.writeframes(b"".join(struct.pack("<h", int(max(-1, min(1, s)) * 32767)) for s in buf))

if __name__ == "__main__":
    main(sys.argv[1])
