package main

import (
	"fmt"
	"math"
)

func add(a, b int64) int64 {
	sum := a + b
	if (a^sum)&(b^sum) < 0 {
		panic("addition overflow")
	}
	return sum
}

// times multiplies by a small positive constant.
func times(a, factor int64) int64 {
	if a > math.MaxInt64/factor || a < math.MinInt64/factor {
		panic("multiplication overflow")
	}
	return a * factor
}

func characters(value int64) int64 {
	magnitude, count := uint64(value), int64(1)
	if value < 0 {
		magnitude, count = -magnitude, 2
	}
	if magnitude >= 10_000_000_000_000_000 {
		magnitude /= 10_000_000_000_000_000
		count += 16
	}
	if magnitude >= 100_000_000 {
		magnitude /= 100_000_000
		count += 8
	}
	if magnitude >= 10_000 {
		magnitude /= 10_000
		count += 4
	}
	if magnitude >= 100 {
		magnitude /= 100
		count += 2
	}
	if magnitude >= 10 {
		count++
	}
	return count
}

func main() {
	var total int64
	for i := int64(0); i < 2_000_000; i++ {
		total = add(total, add(1, add(characters(i), characters(times(i, 3)))))
	}
	fmt.Println(total)
}
