/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at http://mozilla.org/MPL/2.0/. */

use uniffi_bindgen::ComponentInterface;
use uniffi_meta::{Metadata, MetadataGroup, NamespaceMetadata};

pub(crate) fn metadata_group(
    crate_name: &str,
    items: impl IntoIterator<Item = Metadata>,
) -> MetadataGroup {
    MetadataGroup {
        namespace: NamespaceMetadata {
            crate_name: crate_name.into(),
            name: crate_name.into(),
        },
        namespace_docstring: None,
        items: items.into_iter().collect(),
    }
}

pub(crate) fn component_interface(
    crate_name: &str,
    items: impl IntoIterator<Item = Metadata>,
) -> ComponentInterface {
    ComponentInterface::from_metadata(metadata_group(crate_name, items)).unwrap()
}
