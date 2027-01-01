// The workloads of hash_map_peer.fwp, with the same results.
package main

import (
	"fmt"
	"os"
	"runtime"
	"strconv"
	"time"
)

func mix(check, x uint64) uint64 { return (check ^ x) * 0x100000001b3 }

func keysOf(count, different uint64) []uint64 {
	keys := make([]uint64, count)
	for k := range keys {
		keys[k] = (uint64(k)*7919 + 13) % different * 1000003
	}
	return keys
}

func counted[K comparable](keys []K) map[K]uint64 {
	found := map[K]uint64{}
	for _, key := range keys {
		found[key]++
	}
	return found
}

func timed(repeats, check uint64, step func() int) {
	start := time.Now()
	for range repeats {
		check = mix(check, uint64(step()))
	}
	fmt.Println(check, time.Since(start).Nanoseconds())
}

func count[K comparable](repeats uint64, keys []K, number func(K) uint64) {
	var first uint64
	for key, count := range counted(keys) {
		first += number(key) * (count * count)
	}
	timed(repeats, first, func() int { return len(counted(keys)) })
}

func collected(count uint64) int {
	found := map[uint64][]uint64{}
	for value := range count {
		found[1] = append(found[1], value)
	}
	return len(found[1])
}

func number(text string) uint64 {
	n, err := strconv.ParseUint(text, 10, 64)
	if err != nil {
		panic(err)
	}
	return n
}

func main() {
	if len(os.Args) != 4 {
		panic("expected a workload, a size and a number of repeats")
	}
	size, repeats := number(os.Args[2]), number(os.Args[3])
	itself := func(key uint64) uint64 { return key }
	switch os.Args[1] {
	case "integers":
		count(repeats, keysOf(100000, size), itself)
	case "grow":
		count(repeats, keysOf(2*size, size), itself)
	case "text":
		keys := make([]string, 100000)
		for k, key := range keysOf(100000, size) {
			keys[k] = strconv.FormatUint(key, 10)
		}
		count(repeats, keys, func(key string) uint64 { return uint64(len(key)) })
	case "collect":
		timed(repeats, 0, func() int { return collected(size) })
	default:
		panic("unknown workload")
	}
	// Go's allocator does not use malloc, so it reports for itself.
	if os.Getenv("GO_ALLOCATIONS") == "1" {
		var m runtime.MemStats
		runtime.ReadMemStats(&m)
		fmt.Fprintln(os.Stderr, "allocations", m.Mallocs, m.TotalAlloc, m.HeapSys)
	}
}
