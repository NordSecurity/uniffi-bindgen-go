/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at http://mozilla.org/MPL/2.0/. */

package binding_tests

import (
	"testing"

	"github.com/NordSecurity/uniffi-bindgen-go/binding_tests/generated/enum_types"

	"github.com/stretchr/testify/assert"
)

func TestBoxedEnumVariant(t *testing.T) {
	boxed := enum_types.CreateBoxedEnum("inside")
	assert.Equal(t, enum_types.EnumWithBoxedVariantBoxed{Field0: enum_types.BoxedContent{Value: "inside"}}, boxed)
	assert.Equal(t, "inside", enum_types.GetBoxedEnumValue(boxed))
	assert.Equal(t, "empty", enum_types.GetBoxedEnumValue(enum_types.EnumWithBoxedVariantEmpty{}))
}

func TestBoxedRecordArgument(t *testing.T) {
	record := enum_types.BoxedContent{Value: "boxed"}
	assert.Equal(t, record, enum_types.RoundtripBoxedRecord(record))
}
