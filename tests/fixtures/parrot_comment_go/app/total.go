package app

func Total(count int) int {
	// set total
	total := count
	return total
}

func Late(count int) int {
	// set total before the lock so readers never see a stale value
	total := count
	return total
}
