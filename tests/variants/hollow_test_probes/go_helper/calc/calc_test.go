package calc

import "testing"

func assertTotal(t *testing.T, got, want int) {
	t.Helper()
	if got != want {
		t.Errorf("got %d, want %d", got, want)
	}
}

func TestChecksThroughHelper(t *testing.T) {
	assertTotal(t, Total(3), 4)
}
