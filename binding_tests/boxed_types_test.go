/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at http://mozilla.org/MPL/2.0/. */

package binding_tests

import (
	"testing"

	"github.com/NordSecurity/uniffi-bindgen-go/binding_tests/generated/boxed_types"

	"github.com/stretchr/testify/assert"
)

func TestBoxedCompoundArguments(t *testing.T) {
	assert.Equal(t, uint64(6), boxed_types.BoxedVecSum([]uint32{1, 2, 3}))
	assert.Equal(t, uint64(0), boxed_types.BoxedVecSum(nil))
	assert.Equal(t, int64(-5), boxed_types.BoxedMapSum(map[string]int16{"a": 5, "b": -10}))
}

func TestBoxedNestedCompoundRoundtrip(t *testing.T) {
	values := []int8{-1, 0, 1}
	assert.Equal(t, &values, boxed_types.BoxedOptionalVec(&values))
	assert.Nil(t, boxed_types.BoxedOptionalVec(nil))
}

func TestBoxedErrorFunction(t *testing.T) {
	greeting, err := boxed_types.BoxedErrorGreet("Go")
	assert.NoError(t, err)
	assert.Equal(t, "Hello, Go", greeting)

	_, err = boxed_types.BoxedErrorGreet("")
	assert.ErrorIs(t, err, boxed_types.ErrBoxedErrorEmpty)

	// The fields of the boxed error must be read like those of an unboxed one.
	_, err = boxed_types.BoxedErrorGreet("0123456789")
	var tooLong *boxed_types.BoxedErrorTooLong
	if assert.ErrorAs(t, err, &tooLong) {
		assert.Equal(t, uint64(10), tooLong.Len)
		assert.Equal(t, uint64(8), tooLong.Max)
	}
}

func TestBoxedErrorConstructorAndMethod(t *testing.T) {
	_, err := boxed_types.NewBoxedErrorGreeter("")
	assert.ErrorIs(t, err, boxed_types.ErrBoxedErrorEmpty)

	greeter, err := boxed_types.NewBoxedErrorGreeter("Go")
	assert.NoError(t, err)
	defer greeter.Destroy()

	greeting, err := greeter.Greet("Hi")
	assert.NoError(t, err)
	assert.Equal(t, "Hi, Go", greeting)

	_, err = greeter.Greet("")
	assert.ErrorIs(t, err, boxed_types.ErrBoxedErrorEmpty)
}
