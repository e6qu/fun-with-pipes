package main

import "fmt"

const prime = 0x100000001b3

// Already ordered distinct keys, matching the directly constructed fwp set.
// Hash the unsigned LEB128 length followed by little-endian 64-bit keys.
func main() {
	keys := make([]uint64, 1_000_000)
	for i := range keys {
		keys[i] = uint64(i)
	}
	hash := uint64(0xcbf29ce484222325)
	for count := uint64(len(keys)); ; {
		part := count & 0x7f
		count >>= 7
		if count != 0 {
			part |= 0x80
		}
		hash = (hash ^ part) * prime
		if count == 0 {
			break
		}
	}
	for _, key := range keys {
		for shift := 0; shift < 64; shift += 8 {
			hash = (hash ^ (key >> shift & 0xff)) * prime
		}
	}
	fmt.Println(hash)
}
