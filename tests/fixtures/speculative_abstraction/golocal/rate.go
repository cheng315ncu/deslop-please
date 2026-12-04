package golocal

type rateSource interface { rate() int }

type local struct{}

func (local) rate() int { return 1 }
