{#/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at http://mozilla.org/MPL/2.0/. */#}

// This is needed, because as of go 1.24
// type RustBuffer C.RustBuffer cannot have methods,
// RustBuffer is treated as non-local type
{#- See go::remap_ffi_val and go::ffi_invoke, these places
	handle all of the wrapping logic
#}
type GoRustBuffer struct {
	inner C.RustBuffer
}

type RustBufferI interface {
	AsReader() *bytes.Reader
	Free()
	ToGoBytes() []byte
	Data() unsafe.Pointer
	Len() uint64
	Capacity() uint64
}

// C.RustBuffer fields exposed as an interface so they can be accessed in different Go packages.
// See https://github.com/golang/go/issues/13467
type ExternalCRustBuffer interface {
	Data() unsafe.Pointer
	Len() uint64
	Capacity() uint64
}

func RustBufferFromC(b C.RustBuffer) ExternalCRustBuffer {
	return GoRustBuffer {
		inner: b,
	}
}

func CFromRustBuffer(b ExternalCRustBuffer) C.RustBuffer {
	return C.RustBuffer {
		capacity: C.uint64_t(b.Capacity()),
		len: C.uint64_t(b.Len()),
		data: (*C.uchar)(b.Data()),
	}
}

func RustBufferFromExternal(b ExternalCRustBuffer) GoRustBuffer {
	return GoRustBuffer {
		inner: C.RustBuffer {
			capacity: C.uint64_t(b.Capacity()),
			len: C.uint64_t(b.Len()),
			data: (*C.uchar)(b.Data()),
		},
	}
}

func (cb GoRustBuffer) Capacity() uint64 {
	return uint64(cb.inner.capacity)
}

func (cb GoRustBuffer) Len() uint64 {
	return uint64(cb.inner.len)
}

func (cb GoRustBuffer) Data() unsafe.Pointer {
	return unsafe.Pointer(cb.inner.data)
}

func (cb GoRustBuffer) AsReader() *bytes.Reader {
	b := unsafe.Slice((*byte)(cb.inner.data), C.uint64_t(cb.inner.len))
	return bytes.NewReader(b)
}

func (cb GoRustBuffer) Free() {
	rustCall(func( status *C.RustCallStatus) bool {
		C.{{ ci.ffi_rustbuffer_free().name() }}(cb.inner, status)
		return false
	})
}

func (cb GoRustBuffer) ToGoBytes() []byte {
	return C.GoBytes(unsafe.Pointer(cb.inner.data), C.int(cb.inner.len))
}


func stringToRustBuffer(str string) C.RustBuffer {
	if len(str) == 0 {
		return C.RustBuffer{}
	}
	rb, dst := rustBufferAlloc(len(str))
	copy(dst, str)
	return rb
}

func rustBufferAlloc(size int) (C.RustBuffer, []byte) {
	rb := rustCall(func(status *C.RustCallStatus) C.RustBuffer {
		return C.{{ ci.ffi_rustbuffer_alloc().name() }}(C.uint64_t(size), status)
	})
	return rb, unsafe.Slice((*byte)(rb.data), size)
}

func bytesToRustBuffer(b []byte) C.RustBuffer {
	if len(b) == 0 {
		return C.RustBuffer{}
	}
	// We can pass the pointer along here, as it is pinned
	// for the duration of this call
	foreign := C.ForeignBytes {
		len: C.int(len(b)),
		data: (*C.uchar)(unsafe.Pointer(&b[0])),
	}
	
	return rustCall(func( status *C.RustCallStatus) C.RustBuffer {
		return C.{{ ci.ffi_rustbuffer_from_bytes().name() }}(foreign, status)
	})
}

// uniffiLowerBorrowedBytes lowers a `[]byte` passed to a Rust `&[u8]` / `[ByRef] bytes`
// argument without copying it. The result points into b's backing array, so it must only
// be passed directly to the FFI call that borrows it: cgo keeps b pinned for the duration
// of that call, and Rust does not retain the slice after the call returns.
func uniffiLowerBorrowedBytes(b []byte) C.ForeignBytes {
	if len(b) > 1<<31-1 {
		panic("[]byte is too large to be borrowed by Rust (max 2^31-1 bytes)")
	}
	if len(b) == 0 {
		return C.ForeignBytes{}
	}
	return C.ForeignBytes {
		len: C.int(len(b)),
		data: (*C.uchar)(unsafe.Pointer(&b[0])),
	}
}
