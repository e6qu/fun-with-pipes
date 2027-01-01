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

func sub(a, b int64) int64 {
	difference := a - b
	if (a^b)&(a^difference) < 0 {
		panic("subtraction overflow")
	}
	return difference
}

// times multiplies by a small positive constant.
func times(a, factor int64) int64 {
	if a > math.MaxInt64/factor || a < math.MinInt64/factor {
		panic("multiplication overflow")
	}
	return a * factor
}

func main() {
	var i, acc int64 = 100_000_000, 0
	for i != 0 {
		next := sub(i, 1)
		acc = add(acc, times(i, 3)%7)
		i = next
	}
	fmt.Println(acc)
}
