// The workloads of queue_peer.fwp, with the same results. The standard library
// has no deque, so a ring is written here; the heap is container/heap.
package main

import (
	"container/heap"
	"fmt"
	"os"
	"runtime"
	"strconv"
	"time"
)

func mix(check, x uint64) uint64 { return (check ^ x) * 0x100000001b3 }

func next(random uint64) uint64 { return random*6364136223846793005 + 1442695040888963407 }

// count elements from place first; the number of places is a power of two.
type queue struct {
	items        []uint64
	first, count int
}

func (q *queue) pushBack(x uint64) {
	if q.count == len(q.items) {
		larger := make([]uint64, max(8, 2*q.count))
		copied := copy(larger, q.items[q.first:])
		copy(larger[copied:], q.items[:q.first])
		q.items, q.first = larger, 0
	}
	q.items[(q.first+q.count)&(len(q.items)-1)] = x
	q.count++
}

func (q *queue) popFront() uint64 {
	x := q.items[q.first]
	q.first = (q.first + 1) & (len(q.items) - 1)
	q.count--
	return x
}

func (q *queue) popBack() uint64 {
	q.count--
	return q.items[(q.first+q.count)&(len(q.items)-1)]
}

type entry struct{ priority, value uint64 }
type entries []entry

func (e entries) Len() int           { return len(e) }
func (e entries) Less(i, j int) bool { return e[i].priority < e[j].priority }
func (e entries) Swap(i, j int)      { e[i], e[j] = e[j], e[i] }
func (e *entries) Push(x any)        { *e = append(*e, x.(entry)) }
func (e *entries) Pop() any {
	last := len(*e) - 1
	x := (*e)[last]
	*e = (*e)[:last]
	return x
}

func timed(repeats uint64, step func(repeat, check uint64) uint64) {
	var check uint64
	start := time.Now()
	for repeat := range repeats {
		check = step(repeat, check)
	}
	fmt.Println(check, time.Since(start).Nanoseconds())
}

func filled(size uint64) *queue {
	q := &queue{}
	for i := range size {
		q.pushBack(i)
	}
	return q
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
	switch os.Args[1] {
	case "queue":
		q := filled(size)
		timed(repeats, func(_, check uint64) uint64 {
			for i := range size {
				x := q.popFront()
				check = mix(check, x)
				q.pushBack(x + i)
			}
			return check
		})
	case "ends":
		timed(repeats, func(_, check uint64) uint64 {
			q := filled(size)
			for q.count > 0 {
				check = mix(check, q.popFront())
				if q.count > 0 {
					check = mix(check, q.popBack())
				}
			}
			return check
		})
	case "priority":
		held := &entries{}
		for i := range size {
			priority := i * 2654435761 % 4294967296
			heap.Push(held, entry{priority, priority / 2})
		}
		timed(repeats, func(repeat, check uint64) uint64 {
			random := next(repeat + 1)
			for range size {
				e := heap.Pop(held).(entry)
				check = mix(check, e.priority+e.value)
				random = next(random)
				later := e.priority + random>>32
				heap.Push(held, entry{later, later / 2})
			}
			return check
		})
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
