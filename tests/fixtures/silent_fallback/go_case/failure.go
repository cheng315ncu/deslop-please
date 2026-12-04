package go_case

import "strconv"

func Bad(raw string) int {
    number, err := strconv.Atoi(raw)
    if err != nil {
        return 0
    }
    return number
}

func Nearest(stock map[string]int, key string) int {
    count, ok := stock[key]
    if !ok {
        return 0
    }
    return count
}
