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

// The same lists, as slices: built, mapped, filtered and summed.
func main() {
	var total int64
	for round := 0; round < 20; round++ {
		mapped := make([]int64, 1_000_000)
		for i := range mapped {
			mapped[i] = times(int64(i), 3)
		}
		even := mapped[:0]
		for _, x := range mapped {
			if x%2 == 0 {
				even = append(even, x)
			}
		}
		var sum int64
		for _, x := range even {
			sum = add(sum, x)
		}
		total = add(total, sum)
	}
	fmt.Println(total)
}
