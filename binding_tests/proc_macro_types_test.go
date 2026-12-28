/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at http://mozilla.org/MPL/2.0/. */

package binding_tests

import (
	"testing"

	pmt "github.com/NordSecurity/uniffi-bindgen-go/binding_tests/generated/proc_macro_types"

	"github.com/stretchr/testify/assert"
)

func TestRecursiveEnum(t *testing.T) {
	// 1 + (-(2) + 3)
	expr := pmt.ExprAdd{
		Left: pmt.ExprNum{Value: 1},
		Right: pmt.ExprAdd{
			Left:  pmt.ExprNeg{Inner: pmt.ExprNum{Value: 2}},
			Right: pmt.ExprNum{Value: 3},
		},
	}
	assert.Equal(t, int64(2), pmt.Eval(expr))

	sum := pmt.MakeSum([]int64{1, -2, 3})
	assert.Equal(t, expr, sum)
	assert.Equal(t, pmt.ExprNum{Value: 0}, pmt.MakeSum(nil))
}

func TestRecursiveRecordThroughOptionalBox(t *testing.T) {
	head := pmt.MakeList([]int32{1, 2, 3})
	if assert.NotNil(t, head) {
		assert.Equal(t, int32(1), head.Value)
		assert.Equal(t, int32(2), head.Next.Value)
		assert.Equal(t, int32(3), head.Next.Next.Value)
		assert.Nil(t, head.Next.Next.Next)
		assert.Equal(t, []int32{1, 2, 3}, pmt.ListValues(*head))
	}
	assert.Nil(t, pmt.MakeList(nil))
}

func TestRecursiveRecordThroughSequence(t *testing.T) {
	tree := pmt.TreeNode{
		Value: 1,
		Children: []pmt.TreeNode{
			{Value: 2},
			{Value: 3, Children: []pmt.TreeNode{{Value: 4}}},
		},
	}
	assert.Equal(t, int32(10), pmt.TreeSum(tree))

	back := pmt.RoundtripBoxedTree(tree)
	assert.Equal(t, int32(10), pmt.TreeSum(back))
	assert.Equal(t, int32(4), back.Children[1].Children[0].Value)
}

func TestMutuallyRecursiveEnumAndRecord(t *testing.T) {
	value := pmt.JsonObject{Entries: []pmt.JsonEntry{
		{Key: "a", Value: pmt.JsonNull{}},
		{Key: "b", Value: pmt.JsonArray{Items: []pmt.Json{
			pmt.JsonNumber{Value: 1},
			pmt.JsonArray{Items: []pmt.Json{pmt.JsonNumber{Value: 2}}},
		}}},
	}}
	assert.Equal(t, uint32(4), pmt.JsonDepth(value))
	assert.Equal(t, uint32(1), pmt.JsonDepth(pmt.JsonNull{}))
}

func TestRenamedRecordField(t *testing.T) {
	record := pmt.MakeRenamedFields(7, "seven")
	assert.Equal(t, pmt.RenamedFields{RenamedCount: 7, Label: "seven"}, record)
	assert.Equal(t, uint32(3), pmt.RenamedFieldsCount(pmt.RenamedFields{RenamedCount: 3}))
}

func TestHashSetArguments(t *testing.T) {
	union := pmt.SetUnion(
		map[uint32]struct{}{1: {}, 2: {}},
		map[uint32]struct{}{2: {}, 3: {}},
	)
	assert.Equal(t, map[uint32]struct{}{1: {}, 2: {}, 3: {}}, union)
	assert.Empty(t, pmt.SetUnion(nil, nil))

	colors := map[pmt.Color]struct{}{pmt.ColorRed: {}, pmt.ColorGreen: {}}
	assert.Equal(t,
		map[pmt.Color]struct{}{pmt.ColorGreen: {}},
		pmt.ColorsWithout(colors, pmt.ColorRed))
}

func TestHashSetInRecord(t *testing.T) {
	ids := map[int64]struct{}{-1: {}, 1 << 40: {}}
	holder := pmt.SetHolder{
		Tags:     map[string]struct{}{"a": {}, "b": {}},
		Colors:   map[pmt.Color]struct{}{pmt.ColorBlue: {}},
		MaybeIds: &ids,
		Nested:   []map[uint8]struct{}{{1: {}}, {}},
		ByKey:    map[string]map[int32]struct{}{"k": {5: {}, 6: {}}},
	}
	assert.Equal(t, holder, pmt.RoundtripSetHolder(holder))

	empty := pmt.SetHolder{
		Tags:   map[string]struct{}{},
		Colors: map[pmt.Color]struct{}{},
		ByKey:  map[string]map[int32]struct{}{},
	}
	assert.Equal(t, empty, pmt.RoundtripSetHolder(empty))
}

func TestEnumWithExplicitDiscriminants(t *testing.T) {
	assert.Equal(t, pmt.Priority(10), pmt.PriorityLow)
	assert.Equal(t, pmt.Priority(20), pmt.PriorityHigh)
	assert.Equal(t, pmt.PriorityHigh, pmt.HighestPriority())
	assert.Equal(t, pmt.PriorityLow, pmt.RoundtripPriority(pmt.PriorityLow))
	assert.Equal(t, pmt.PriorityHigh, pmt.RoundtripPriority(pmt.PriorityHigh))
}
