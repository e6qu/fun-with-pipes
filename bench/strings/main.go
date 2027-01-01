package main

import (
	"fmt"
	"math"
	"strconv"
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

// Each line goes into one buffer on the stack, as in C.
func main() {
	var total int64
	var buffer [64]byte
	for i := int64(0); i < 2_000_000; i++ {
		line := append(buffer[:0], '#')
		line = strconv.AppendInt(line, i, 10)
		line = strconv.AppendInt(line, times(i, 3), 10)
		total = add(total, int64(len(line)))
	}
	fmt.Println(total)
}
