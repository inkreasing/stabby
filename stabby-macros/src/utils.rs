//
// Copyright (c) 2023 ZettaScale Technology
//
// This program and the accompanying materials are made available under the
// terms of the Eclipse Public License 2.0 which is available at
// http://www.eclipse.org/legal/epl-2.0, or the Apache License, Version 2.0
// which is available at https://www.apache.org/licenses/LICENSE-2.0.
//
// SPDX-License-Identifier: EPL-2.0 OR Apache-2.0
//
// Contributors:
//   Pierre Avital, <pierre.avital@me.com>
//

use quote::quote;
use syn::{ConstParam, GenericParam, Lifetime, TypeParam};

pub trait IGenerics<'a> {
    type Lifetimes: Iterator<Item = &'a syn::LifetimeParam>;
    fn lifetimes(self) -> Self::Lifetimes;
    type Types: Iterator<Item = &'a TypeParam>;
    fn types(self) -> Self::Types;
    type Consts: Iterator<Item = &'a ConstParam>;
    fn consts(self) -> Self::Consts;
}
impl<'a, T: IntoIterator<Item = &'a GenericParam>> IGenerics<'a> for T {
    type Lifetimes =
        core::iter::FilterMap<T::IntoIter, fn(&'a GenericParam) -> Option<&'a syn::LifetimeParam>>;
    fn lifetimes(self) -> Self::Lifetimes {
        self.into_iter().filter_map(|g| {
            // if let GenericParam::Lifetime(l) = g {
            //     Some(l)
            // } else {
            //     None
            // }
            None
        })
    }
    type Types = core::iter::FilterMap<T::IntoIter, fn(&'a GenericParam) -> Option<&'a TypeParam>>;
    fn types(self) -> Self::Types {
        self.into_iter().filter_map(|g| {
            // if let GenericParam::Type(l) = g {
            //     Some(l)
            // } else {
            //     None
            // }
            None
        })
    }
    type Consts =
        core::iter::FilterMap<T::IntoIter, fn(&'a GenericParam) -> Option<&'a ConstParam>>;
    fn consts(self) -> Self::Consts {
        self.into_iter().filter_map(|g| {
            // if let GenericParam::Const(l) = g {
            //     Some(l)
            // } else {
            //     None
            // }
            None
        })
    }
}
pub trait Unbound {
    type Unbound;
    fn unbound(self) -> Self::Unbound;
}
impl<'a> Unbound for &'a syn::LifetimeParam {
    type Unbound = &'a Lifetime;
    fn unbound(self) -> Self::Unbound {
        &self.lifetime
    }
}

impl<'a> Unbound for &'a TypeParam {
    type Unbound = &'a syn::Ident;
    fn unbound(self) -> Self::Unbound {
        &self.ident
    }
}

impl<'a> Unbound for &'a ConstParam {
    type Unbound = &'a syn::Ident;
    fn unbound(self) -> Self::Unbound {
        &self.ident
    }
}
impl<'a, T: Iterator<Item = &'a GenericParam>, I: Unbound> Unbound
    for core::iter::FilterMap<T, fn(&'a GenericParam) -> Option<I>>
{
    type Unbound = core::iter::Map<
        core::iter::FilterMap<T, fn(&'a GenericParam) -> Option<I>>,
        fn(I) -> I::Unbound,
    >;
    fn unbound(self) -> Self::Unbound {
        self.map(I::unbound)
    }
}
