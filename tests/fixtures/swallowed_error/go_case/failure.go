package go_case

import "strconv"

func Bad(raw string) int {
    number, _ := strconv.Atoi(raw)
    return number
}

func Nearest(raw string) (int, error) {
    return strconv.Atoi(raw)
}
