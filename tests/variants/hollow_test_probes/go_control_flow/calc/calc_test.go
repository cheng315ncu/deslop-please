package calc

import "testing"

func TestEarlyReturn(t *testing.T) {
	if Total(3) == 4 {
		return
	}
	t.Fatal("Total(3) != 4")
}

func TestSwitch(t *testing.T) {
	switch Total(3) {
	case 4:
	default:
		t.Error("Total(3) != 4")
	}
}
