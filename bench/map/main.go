package main

import (
	"cmp"
	"fmt"
	"math"
	"slices"
)

type pair struct{ key, value int64 }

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

func key(i int64) int64 { return times(i, 7919) % 1_000_003 }

// Contiguous sorted pairs with bisection lookups, as in C and fwp.
func main() {
	table := make([]pair, 500_000)
	for i := range table {
		table[i] = pair{key(int64(i)), int64(i)}
	}
	slices.SortFunc(table, func(a, b pair) int { return cmp.Compare(a.key, b.key) })
	fmt.Println(len(table))
	var sum int64
	for i := int64(0); i < 2_000_000; i++ {
		wanted := key(i)
		low, high := 0, len(table)
		for low < high {
			middle := int(uint(low+high) >> 1)
			if table[middle].key < wanted {
				low = middle + 1
			} else {
				high = middle
			}
		}
		if low < len(table) && table[low].key == wanted {
			sum = add(sum, table[low].value)
		}
	}
	fmt.Println(sum)
}
