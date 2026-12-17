/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at http://mozilla.org/MPL/2.0/. */

package binding_tests

import (
	"bytes"
	"runtime"
	"sync"
	"testing"

	"github.com/NordSecurity/uniffi-bindgen-go/binding_tests/generated/borrowed_bytes"

	"github.com/stretchr/testify/assert"
)

func TestBorrowedBytesFunctions(t *testing.T) {
	data := []byte{1, 2, 3, 250}
	assert.Equal(t, uint32(4), borrowed_bytes.BorrowedLen(data))
	assert.Equal(t, uint64(256), borrowed_bytes.BorrowedSum(data))
	assert.Equal(t, data, borrowed_bytes.BorrowedCopy(data))
}

func TestBorrowedBytesEmpty(t *testing.T) {
	assert.Equal(t, uint32(0), borrowed_bytes.BorrowedLen(nil))
	assert.Equal(t, uint32(0), borrowed_bytes.BorrowedLen([]byte{}))
	assert.Empty(t, borrowed_bytes.BorrowedCopy(nil))
}

func TestBorrowedBytesSubslice(t *testing.T) {
	// The borrowed pointer must start at the sub-slice, not at its backing array.
	data := []byte{9, 9, 1, 2, 3, 9}
	assert.Equal(t, []byte{1, 2, 3}, borrowed_bytes.BorrowedCopy(data[2:5]))
}

func TestBorrowedBytesLarge(t *testing.T) {
	data := make([]byte, 4<<20)
	for i := range data {
		data[i] = byte(i)
	}
	assert.Equal(t, uint32(len(data)), borrowed_bytes.BorrowedLen(data))
	assert.Equal(t, data, borrowed_bytes.BorrowedCopy(data))
}

func TestBorrowedBytesMixedWithOwned(t *testing.T) {
	result := borrowed_bytes.BorrowedConcat([]byte("abc-"), []byte("def"), []byte("-ghi"))
	assert.Equal(t, []byte("abc-def-ghi"), result)
}

func TestBorrowedBytesThrows(t *testing.T) {
	first, err := borrowed_bytes.BorrowedFirst([]byte{42, 43})
	assert.NoError(t, err)
	assert.Equal(t, uint8(42), first)

	_, err = borrowed_bytes.BorrowedFirst(nil)
	assert.ErrorIs(t, err, borrowed_bytes.ErrBorrowedBytesErrorEmpty)
}

func TestBorrowedBytesObject(t *testing.T) {
	counter := borrowed_bytes.NewByteCounter([]byte{1, 2})
	assert.Equal(t, uint64(2), counter.Total())
	assert.Equal(t, uint64(5), counter.Add([]byte{3, 4, 5}))
	assert.Equal(t, uint64(5), counter.Add(nil))
	assert.Equal(t, uint64(5), counter.Total())
}

func TestBorrowedBytesConcurrentWithGC(t *testing.T) {
	var wg sync.WaitGroup
	for g := 1; g <= 8; g++ {
		wg.Add(1)
		go func(seed byte) {
			defer wg.Done()
			for i := 0; i < 200; i++ {
				data := bytes.Repeat([]byte{seed}, 1024+i)
				want := uint64(seed) * uint64(len(data))
				if got := borrowed_bytes.BorrowedSum(data); got != want {
					t.Errorf("BorrowedSum: got %d, want %d", got, want)
					return
				}
				if i%50 == 0 {
					runtime.GC()
				}
			}
		}(byte(g))
	}
	wg.Wait()
}

// The tests below call the UDL half of the fixture, where the same API is declared with
// `[ByRef] bytes` arguments. They repeat the cheap tests; the large-slice and GC stress
// tests are left to the proc-macro half, as the Go-side lowering is the same code for both.

func TestBorrowedBytesUdlFunctions(t *testing.T) {
	data := []byte{1, 2, 3, 250}
	assert.Equal(t, uint32(4), borrowed_bytes.UdlBorrowedLen(data))
	assert.Equal(t, uint64(256), borrowed_bytes.UdlBorrowedSum(data))
	assert.Equal(t, data, borrowed_bytes.UdlBorrowedCopy(data))
}

func TestBorrowedBytesUdlEmpty(t *testing.T) {
	assert.Equal(t, uint32(0), borrowed_bytes.UdlBorrowedLen(nil))
	assert.Equal(t, uint32(0), borrowed_bytes.UdlBorrowedLen([]byte{}))
	assert.Empty(t, borrowed_bytes.UdlBorrowedCopy(nil))
}

func TestBorrowedBytesUdlSubslice(t *testing.T) {
	data := []byte{9, 9, 1, 2, 3, 9}
	assert.Equal(t, []byte{1, 2, 3}, borrowed_bytes.UdlBorrowedCopy(data[2:5]))
}

func TestBorrowedBytesUdlMixedWithOwned(t *testing.T) {
	result := borrowed_bytes.UdlBorrowedConcat([]byte("abc-"), []byte("def"), []byte("-ghi"))
	assert.Equal(t, []byte("abc-def-ghi"), result)
}

func TestBorrowedBytesUdlThrows(t *testing.T) {
	first, err := borrowed_bytes.UdlBorrowedFirst([]byte{42, 43})
	assert.NoError(t, err)
	assert.Equal(t, uint8(42), first)

	_, err = borrowed_bytes.UdlBorrowedFirst(nil)
	assert.ErrorIs(t, err, borrowed_bytes.ErrUdlBorrowedBytesErrorEmpty)
}

func TestBorrowedBytesUdlObject(t *testing.T) {
	counter := borrowed_bytes.NewUdlByteCounter([]byte{1, 2})
	assert.Equal(t, uint64(2), counter.Total())
	assert.Equal(t, uint64(5), counter.Add([]byte{3, 4, 5}))
	assert.Equal(t, uint64(5), counter.Add(nil))
	assert.Equal(t, uint64(5), counter.Total())
}
