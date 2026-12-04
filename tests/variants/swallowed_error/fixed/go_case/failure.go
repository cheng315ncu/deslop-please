package go_case

import "strconv"

func Bad(raw string) (int, error) {
    return strconv.Atoi(raw)
}
