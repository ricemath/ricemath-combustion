package combustion

import "testing"

func TestNasa9Replay(t *testing.T) {
	portNasaReplay[float64](t, "nasa9", 21, 5)
	portNasaReplay[float32](t, "nasa9", 21, 5)
}
