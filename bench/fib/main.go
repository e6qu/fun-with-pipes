package main

import "fmt"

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

func fib(n int64) int64 {
	if n == 0 || n == 1 {
		return n
	}
	return add(fib(sub(n, 1)), fib(sub(n, 2)))
}

func main() {
	fmt.Println(fib(35))
}
