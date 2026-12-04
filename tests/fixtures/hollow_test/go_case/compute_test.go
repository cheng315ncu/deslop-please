package go_case

import "testing"

func TestIgnoresTotal(t *testing.T) {
    Total(3)
}

func TestVerifiesTotal(t *testing.T) {
    if got := Total(3); got != 4 {
        t.Fatalf("Total(3) = %d; want 4", got)
    }
}
