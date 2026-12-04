package go_case

import "testing"

func TestIgnoresTotal(t *testing.T) {
    if Total(3) != 4 { t.Fatal("expected 4") }
}

func TestVerifiesTotal(t *testing.T) {
    if got := Total(3); got != 4 {
        t.Fatalf("Total(3) = %d; want 4", got)
    }
}
