// The workloads of collection_peer.fwp, with the same results. Sums are checked
// for overflow, as in fwp. A map is a slice of entries sorted by key.
package main

import (
	"fmt"
	"math/bits"
	"os"
	"runtime"
	"sort"
	"strconv"
	"time"
)

type entry struct{ key, value int64 }

func add(a, b int64) int64 {
	sum := a + b
	if (a^sum)&(b^sum) < 0 {
		panic("overflow")
	}
	return sum
}

// Both numbers are at least zero here.
func times(a, b int64) int64 {
	high, low := bits.Mul64(uint64(a), uint64(b))
	if high != 0 || int64(low) < 0 {
		panic("overflow")
	}
	return int64(low)
}

func entries(size, step int64) []entry {
	m := make([]entry, size)
	for i := range m {
		m[i] = entry{int64(i) * step, int64(i) * 7919 % 1000003}
	}
	return m
}

func shown(m []entry) int64 {
	answer := int64(len(m))
	at := sort.Search(len(m), func(i int) bool { return m[i].key >= 6 })
	if at < len(m) && m[at].key == 6 {
		answer += m[at].value
	}
	return answer
}

func merged(a, b []entry, i int64) []entry {
	var made []entry
	x, y := 0, 0
	for x < len(a) || y < len(b) {
		if y == len(b) || (x < len(a) && a[x].key < b[y].key) {
			made = append(made, a[x])
			x++
		} else if x == len(a) || b[y].key < a[x].key {
			made = append(made, b[y])
			y++
		} else {
			made = append(made, entry{a[x].key, add(add(a[x].value, b[y].value), i)})
			x++
			y++
		}
	}
	return made
}

//go:noinline
func halved(xs []int64, i int64) []int64 {
	made := make([]int64, len(xs))
	for at, x := range xs {
		made[at] = add(x, i) / 2
	}
	return made
}

func main() {
	if len(os.Args) != 4 {
		panic("expected a workload, a size and a number of repeats")
	}
	size, err := strconv.ParseInt(os.Args[2], 10, 64)
	if err != nil {
		panic(err)
	}
	repeats, err := strconv.ParseInt(os.Args[3], 10, 64)
	if err != nil {
		panic(err)
	}
	numbers := func() []int64 {
		xs := make([]int64, size)
		for i := range xs {
			xs[i] = int64(i) * 7919 % 1000003
		}
		return xs
	}
	var answer func(i int64) int64
	switch os.Args[1] {
	case "sum":
		xs := numbers()
		answer = func(i int64) int64 {
			total := int64(0)
			for _, x := range xs {
				total = add(total, x)
			}
			return add(total, i)
		}
	case "any":
		xs := numbers()
		answer = func(i int64) int64 {
			for _, x := range xs {
				if x == -1-i {
					return 1
				}
			}
			return 0
		}
	case "count":
		xs := numbers()
		answer = func(i int64) int64 {
			found := int64(0)
			for _, x := range xs {
				if x < 500000+i {
					found++
				}
			}
			return found
		}
	case "words":
		xs := make([]string, size)
		for i := range xs {
			xs[i] = strconv.Itoa(i * 7919 % 1000)
		}
		answer = func(i int64) int64 {
			wanted := strconv.FormatInt(i%1000, 10)
			found := int64(0)
			for _, x := range xs {
				if x == wanted {
					found++
				}
			}
			return found
		}
	case "halves":
		xs := numbers()
		answer = func(i int64) int64 { return halved(xs, i)[1] }
	case "entries":
		m := entries(size, 2)
		answer = func(i int64) int64 {
			total := int64(0)
			for _, e := range m {
				total = add(total, times(e.key, e.value))
			}
			return add(total, i)
		}
	case "filter":
		m := entries(size, 2)
		answer = func(i int64) int64 {
			var made []entry
			for _, e := range m {
				if (e.value+i)%2 == 1 {
					made = append(made, e)
				}
			}
			return shown(made)
		}
	case "merge":
		m, other := entries(size, 2), entries(size, 3)
		answer = func(i int64) int64 { return shown(merged(m, other, i)) }
	default:
		panic("unknown workload")
	}
	start := time.Now()
	check := uint64(0)
	for i := int64(0); i < repeats; i++ {
		check = (check ^ uint64(answer(i))) * 0x100000001b3
	}
	elapsed := time.Since(start).Nanoseconds()
	fmt.Println(check, elapsed)
	if os.Getenv("GO_ALLOCATIONS") == "1" {
		var found runtime.MemStats
		runtime.ReadMemStats(&found)
		fmt.Fprintln(os.Stderr, "allocations", found.Mallocs, found.TotalAlloc, found.HeapSys)
	}
}
