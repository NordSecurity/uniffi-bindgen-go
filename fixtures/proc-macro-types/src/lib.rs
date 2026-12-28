/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at http://mozilla.org/MPL/2.0/. */

//! Types added in UniFFI 0.32: recursive types, `Box<T>`, renamed record fields and `HashSet<T>`.

use std::collections::{HashMap, HashSet};

uniffi::setup_scaffolding!("proc_macro_types");

// Recursive types

/// A self-referential enum. Recursion goes through `Box`.
#[derive(Clone, Debug, uniffi::Enum)]
pub enum Expr {
    Num { value: i64 },
    Neg { inner: Box<Expr> },
    Add { left: Box<Expr>, right: Box<Expr> },
}

fn eval_expr(expr: &Expr) -> i64 {
    match expr {
        Expr::Num { value } => *value,
        Expr::Neg { inner } => -eval_expr(inner),
        Expr::Add { left, right } => eval_expr(left) + eval_expr(right),
    }
}

#[uniffi::export]
pub fn eval(expr: Expr) -> i64 {
    eval_expr(&expr)
}

/// Builds `v0 + (v1 + (... + vN))`, wrapping negative values in `Neg`.
#[uniffi::export]
pub fn make_sum(values: Vec<i64>) -> Expr {
    let leaf = |v: i64| {
        if v < 0 {
            Expr::Neg {
                inner: Box::new(Expr::Num { value: -v }),
            }
        } else {
            Expr::Num { value: v }
        }
    };
    let mut values = values.into_iter().rev();
    let Some(last) = values.next() else {
        return Expr::Num { value: 0 };
    };
    values.fold(leaf(last), |acc, v| Expr::Add {
        left: Box::new(leaf(v)),
        right: Box::new(acc),
    })
}

/// A self-referential record. Recursion goes through `Option<Box<_>>`.
#[derive(uniffi::Record)]
pub struct LinkedNode {
    pub value: i32,
    pub next: Option<Box<LinkedNode>>,
}

#[uniffi::export]
pub fn make_list(values: Vec<i32>) -> Option<LinkedNode> {
    values.into_iter().rev().fold(None, |next, value| {
        Some(LinkedNode {
            value,
            next: next.map(Box::new),
        })
    })
}

#[uniffi::export]
pub fn list_values(head: LinkedNode) -> Vec<i32> {
    let mut values = vec![head.value];
    let mut next = head.next;
    while let Some(node) = next {
        values.push(node.value);
        next = node.next;
    }
    values
}

/// A record that recurses through a `Vec`.
#[derive(uniffi::Record)]
pub struct TreeNode {
    pub value: i32,
    pub children: Vec<TreeNode>,
}

#[uniffi::export]
pub fn tree_sum(node: TreeNode) -> i32 {
    node.value + node.children.into_iter().map(tree_sum).sum::<i32>()
}

/// A boxed record used directly as an argument and return type.
#[uniffi::export]
pub fn roundtrip_boxed_tree(node: Box<TreeNode>) -> Box<TreeNode> {
    node
}

/// Mutually recursive enum and record.
#[derive(uniffi::Enum)]
pub enum Json {
    Null,
    Number { value: f64 },
    Array { items: Vec<Json> },
    Object { entries: Vec<JsonEntry> },
}

#[derive(uniffi::Record)]
pub struct JsonEntry {
    pub key: String,
    pub value: Json,
}

#[uniffi::export]
pub fn json_depth(value: Json) -> u32 {
    match value {
        Json::Null | Json::Number { .. } => 1,
        Json::Array { items } => 1 + items.into_iter().map(json_depth).max().unwrap_or(0),
        Json::Object { entries } => {
            1 + entries
                .into_iter()
                .map(|e| json_depth(e.value))
                .max()
                .unwrap_or(0)
        }
    }
}

// Renamed record fields

#[derive(uniffi::Record)]
pub struct RenamedFields {
    #[uniffi(name = "renamed_count")]
    pub count: u32,
    pub label: String,
}

#[uniffi::export]
pub fn make_renamed_fields(count: u32, label: String) -> RenamedFields {
    RenamedFields { count, label }
}

#[uniffi::export]
pub fn renamed_fields_count(value: RenamedFields) -> u32 {
    value.count
}

// HashSet

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, uniffi::Enum)]
pub enum Color {
    Red,
    Green,
    Blue,
}

#[derive(uniffi::Record)]
pub struct SetHolder {
    pub tags: HashSet<String>,
    pub colors: HashSet<Color>,
    pub maybe_ids: Option<HashSet<i64>>,
    pub nested: Vec<HashSet<u8>>,
    pub by_key: HashMap<String, HashSet<i32>>,
}

#[uniffi::export]
pub fn roundtrip_set_holder(holder: SetHolder) -> SetHolder {
    holder
}

#[uniffi::export]
pub fn set_union(a: HashSet<u32>, b: HashSet<u32>) -> HashSet<u32> {
    a.union(&b).copied().collect()
}

#[uniffi::export]
pub fn colors_without(colors: HashSet<Color>, removed: Color) -> HashSet<Color> {
    colors.into_iter().filter(|c| *c != removed).collect()
}

#[repr(u8)]
#[derive(Clone, Copy, uniffi::Enum)]
pub enum Priority {
    Low = 10,
    High = 20,
}

#[uniffi::export]
pub fn highest_priority() -> Priority {
    Priority::High
}

#[uniffi::export]
pub fn roundtrip_priority(priority: Priority) -> Priority {
    priority
}
