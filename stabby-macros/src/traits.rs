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

use std::ops::Deref;

use proc_macro2::{Ident, Span, TokenStream};
use quote::{quote, ToTokens};
use syn::{
    spanned::Spanned,
    token::{Const, Mut, Unsafe},
    Abi, AngleBracketedGenericArguments, BoundLifetimes, Expr, Lifetime, PatType, Path,
    PathArguments, PathSegment, Receiver, Signature, TraitItemFn, TraitItemType, Type, TypeArray,
    TypeBareFn, TypeGroup, TypeParen, TypePath, TypePtr, TypeReference, TypeTuple,
};

use crate::{
    utils::{IGenerics},
};
#[derive(Clone, Default)]
struct SelfDependentTypes {
    inner: Vec<()>,
}
impl SelfDependentTypes {
    fn push(&mut self, ty: Ty) -> bool {
        if self.find(&ty).is_none() {
            // self.inner.push(ty);
            true
        } else {
            false
        }
    }
    fn extend(&mut self, it: impl Iterator<Item = Ty>) {
        for ty in it {
            self.push(ty);
        }
    }
    fn find(&self, ty: &Ty) -> Option<usize> {
        let tystr = quote!(#ty).to_string();
        self.iter().position(|t| quote!(#t).to_string() == tystr)
    }
    fn unselfed(&self, elem: &Ty) -> Ty {
        todo!()
    }
    fn unselfed_iter(&self) -> impl Iterator<Item = Ident> {
        (0..self.inner.len()).map(Self::unselfed_n)
    }
    fn unselfed_n(i: usize) -> Ident {
        quote::format_ident!("_stabby_unselfed_{i}")
    }
}
impl Deref for SelfDependentTypes {
    type Target = [Ty];
    fn deref(&self) -> &Self::Target {
        todo!()
    }
}
struct DynTraitDescription<'a> {
    ident: &'a Ident,
    vis: &'a syn::Visibility,
    generics: &'a syn::Generics,
    functions: Vec<DynTraitFn<'a>>,
    mut_functions: Vec<DynTraitFn<'a>>,
    self_dependent_types: SelfDependentTypes,
    vt_attrs: Vec<proc_macro2::TokenStream>,
    bounds: Vec<DynTraitBound>,
    check_bounds: bool,
}
struct DynTraitBound {
    target: Ty,
    lifetimes: Option<BoundLifetimes>,
    bound: Result<Ty, Lifetime>,
}
struct DynTraitFn<'a> {
    ident: &'a Ident,
    generics: &'a syn::Generics,
    abi: TokenStream,
    unsafety: Option<syn::token::Unsafe>,
    receiver: Receiver,
    inputs: Vec<Ty>,
    output: Option<Ty>,
}
impl quote::ToTokens for DynTraitFn<'_> {
    fn to_tokens(&self, tokens: &mut TokenStream) {
        todo!()
    }
}
struct SubAttr {
    inner: proc_macro2::TokenStream,
}
impl syn::parse::Parse for SubAttr {
    fn parse(input: syn::parse::ParseStream) -> syn::Result<Self> {
        todo!()
    }
}
impl<'a> From<(&'a mut syn::ItemTrait, bool)> for DynTraitDescription<'a> {
    fn from(_a: (&'a mut syn::ItemTrait, bool)) -> Self {
        todo!()
    }
}
impl DynTraitFn<'_> {
    fn self_dependent_types(&self) -> Vec<Ty> {
        todo!()
    }
}
impl DynTraitDescription<'_> {
    fn vtid(&self) -> Ident {
        quote::format_ident!("StabbyVtable{}", self.ident)
    }
    fn vt_generics<const BOUNDED: bool>(&self) -> TokenStream {
        todo!()
    }
    // most of the slowdown
    fn vtable(&self) -> TokenStream {
        let st = crate::tl_mod();
        let vtid = self.vtid();
        let vis = self.vis;
        let vt_generics = self.vt_generics::<true>();
        let nbvt_generics = self.vt_generics::<false>();
        let vt_attrs = &self.vt_attrs;
        let mut vt_bounds: Vec<TokenStream> = todo!();
        let fns = &self.functions;
        let mut_fns = &self.mut_functions;
        let fn_args: Vec<TokenStream> = todo!();
        let mut_fn_args: Vec<TokenStream> = todo!();
        let fn_ids = fns.iter().map(|f| f.ident).collect::<Vec<_>>();
        let mut_fn_ids = mut_fns.iter().map(|f| f.ident).collect::<Vec<_>>();
        let all_fn_ids: Vec<TokenStream> = todo!();
        let all_fn_fts: Vec<TokenStream> = todo!();
        let all_stabled_fns: Vec<TokenStream> = todo!();
        let trait_id = self.ident;
        let trait_generics = &self.generics.params;
        let trait_lts = trait_generics.lifetimes().collect::<Vec<_>>();
        let trait_types = trait_generics.types().collect::<Vec<_>>();
        let trait_consts = trait_generics.consts().collect::<Vec<_>>();
        let unbound_trait_lts: Vec<&Lifetime> = Vec::new();
        let unbound_trait_types: Vec<&syn::Ident> = Vec::new();
        let unbound_trait_consts: Vec<&syn::Ident> = Vec::new();
        let dyntrait_types = self
            .self_dependent_types
            .unselfed_iter()
            .collect::<Vec<_>>();
        let sdts: &[_] = &self.self_dependent_types;
        // this does maybe 2 percent or maybe not
        let sdtbounds = sdts.iter().map(|ty| {
            self.bounds
                .iter()
                .fold(
                    None,
                    |acc,
                     DynTraitBound {
                         target,
                         lifetimes,
                         bound,
                     }| {
                        let Ty::SelfReferential(target) = target else {
                            return acc;
                        };
                        if &**target == ty {
                            let bound = match bound {
                                Ok(bound) => quote!(#lifetimes #bound),
                                Err(lt) => quote!(#lt),
                            };
                            Some(match acc {
                                Some(acc) => quote!(#acc + #bound),
                                None => quote!(#bound),
                            })
                        } else {
                            acc
                        }
                    },
                )
                .map(|bounds| quote!(: #bounds))
        });
        let sdtbounds: Vec<TokenStream> = todo!();
        let trait_to_vt_bindings: Vec<TokenStream> = todo!();

        let vt_signature: TokenStream = todo!();
        let self_as_trait: TokenStream = todo!();
        let traitid_dyn = quote::format_ident!("{}Dyn", trait_id);
        let traitid_dynmut = quote::format_ident!("{}DynMut", trait_id);

        let vt_doc = String::new();
        let vtable_decl: TokenStream = todo!();

        let all_fn_bindings: Vec<TokenStream> = todo!();
        // this is doing something maybe 2 percent?
        let all_fn_bindings = fns
            .iter()
            // .chain(mut_fns)
            .map(|fn_ptr | {
                let DynTraitFn {
                    ident,
                    generics,
                    abi,
                    unsafety,
                    receiver: syn::Receiver {mutability, reference: Some((_, receiver_lt)), self_token, ..},
                    inputs,
                    output,
                } = fn_ptr else {panic!("Only references and mutable references are supported")};
                let st = quote!(#st);
                let ext_ident = quote::format_ident!("ext_{}", ident);
                let arg_names = (0..inputs.len())
                    .map(|i| quote::format_ident!("_{i}"))
                    .collect::<Vec<_>>();
                let arg_tys = inputs.iter().map(| ty| self.self_dependent_types.unselfed(ty)).collect::<Vec<_>>();
                let args = arg_names
                    .iter()
                    .zip(arg_tys.iter())
                    .map(|(name, ty)| quote!(#name: #ty))
                    .collect::<Vec<_>>();
                let mut arg_lts = generics.lifetimes().cloned().collect::<Vec<_>>();
                let output = output.as_ref().map(|ty| {
                    let ty = self.self_dependent_types.unselfed(ty);
                    quote!(-> #ty)
                });
                let receiver_lt = if let Some(lt) = receiver_lt {
                    lt.clone()
                } else {
                    let default_lt = Lifetime::new("'stabby_receiver_lt", self_token.span());
                    arg_lts.push(syn::LifetimeParam::new(default_lt.clone()));
                    default_lt
                };
                let receiver = if mutability.is_some() {
                    quote!(#st::AnonymRefMut<#receiver_lt>)
                } else {
                    quote!(#st::AnonymRef<#receiver_lt>)
                };
                let as_ref = if mutability.is_some() {
                    quote!(as_mut())
                } else {
                    quote!(as_ref())
                };
                let mut ctor = quote!(#st::StableLike::new({
                    #unsafety #abi fn #ext_ident <
                        'stabby_local_lt,
                        #(#trait_lts,)*
                        #(#arg_lts,)*
                        StabbyArbitraryType: 'stabby_local_lt,
                        #(#dyntrait_types,)*
                        #(#trait_types,)*
                        #(#trait_consts,)*
                    >(this: #receiver, _lt_proof: ::core::marker::PhantomData<&#receiver_lt &'stabby_local_lt ()>, #(#args,)*) #output
                    where
                        StabbyArbitraryType: #trait_id <#(#unbound_trait_lts,)* #(#unbound_trait_types,)* #(#unbound_trait_consts,)* #(#trait_to_vt_bindings,)* >,
                        #(#vt_bounds)*
                        #(#unbound_trait_types: 'stabby_local_lt,)*
                        #(#dyntrait_types: 'stabby_local_lt,)* {
                        unsafe {
                            #self_as_trait :: #ident(
                                this.cast::<StabbyArbitraryType>().#as_ref,
                                #(#arg_names,)*
                            )
                        }
                    }
                    #ext_ident :: < StabbyArbitraryType, #(#dyntrait_types,)* #(#unbound_trait_types,)* #(#unbound_trait_consts,)*  > as for <
                    #(#arg_lts,)*
                > #unsafety #abi fn (#receiver, ::core::marker::PhantomData<&#receiver_lt &'stabby_vt_lt ()>, #(#arg_tys,)*) #output
                }));
                if self.check_bounds {
                    ctor = quote!(#st::StableIf::new(#ctor))
                }
                quote!(#ident: unsafe {#ctor},)
            })
            .collect::<Vec<_>>();

        let vtid_str = vtid.to_string();
        let all_fn_ids_str: Vec<String> = Vec::new();
        let allow_clippy: TokenStream = todo!();
        quote! {
            #allow_clippy
            #[doc = #vt_doc]
            #vtable_decl
            impl<'stabby_vt_lt, #vt_generics > Clone for #vtid < 'stabby_vt_lt, #nbvt_generics > where #(#vt_bounds)* {
                fn clone(&self) -> Self {
                    *self
                }
            }
            #allow_clippy
            impl<'stabby_vt_lt, #vt_generics > Copy for #vtid < 'stabby_vt_lt, #nbvt_generics > where #(#vt_bounds)* {}
            #allow_clippy
            impl<'stabby_vt_lt, #vt_generics > core::cmp::PartialEq for #vtid < 'stabby_vt_lt, #nbvt_generics > where #(#vt_bounds)*{
                fn eq(&self, other: &Self) -> bool {
                    #(core::ptr::eq((*unsafe{self.#all_fn_ids.as_ref_unchecked()}) as *const (), (*unsafe{other.#all_fn_ids.as_ref_unchecked()}) as *const _) &&)* true
                }
            }
            #allow_clippy
            impl<'stabby_vt_lt, #vt_generics > core::hash::Hash for #vtid < 'stabby_vt_lt, #nbvt_generics > where #(#vt_bounds)*{
                fn hash<H: core::hash::Hasher>(&self, state: &mut H) {
                    #(self.#all_fn_ids.hash(state);)*
                }
            }
            #allow_clippy
            impl<'stabby_vt_lt, #vt_generics > core::fmt::Debug for #vtid < 'stabby_vt_lt, #nbvt_generics > where #(#vt_bounds)*{
                fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
                    let mut s = f.debug_struct(#vtid_str);
                    #(s.field(#all_fn_ids_str, &core::format_args!("{:p}", unsafe{self.#all_fn_ids.as_ref_unchecked()}));)*
                    s.finish()
                }
            }

            #allow_clippy
            impl<
                'stabby_vt_lt,
                #(#trait_lts,)*
                StabbyArbitraryType,
                #(#dyntrait_types,)*
                #(#trait_types,)*
                #(#trait_consts,)*
            > #st::vtable::IConstConstructor<'stabby_vt_lt, StabbyArbitraryType> for #vt_signature
            where
                StabbyArbitraryType: #trait_id <#(#unbound_trait_lts,)* #(#unbound_trait_types,)* #(#unbound_trait_consts,)* #(#trait_to_vt_bindings,)* >,
                #(#vt_bounds)*
                #(#trait_lts: 'stabby_vt_lt,)*
                #(#unbound_trait_types: 'stabby_vt_lt,)*
                #(#dyntrait_types: 'stabby_vt_lt,)* {
                #[doc = #vt_doc]
                #st::impl_vtable_constructor!(
                    const VTABLE_REF: &'stabby_vt_lt #vt_signature =  &#vtid {
                        #(
                            #all_fn_bindings
                        )*
                    };=>
                    const VTABLE: #vt_signature =  #vtid {
                        #(
                            #all_fn_bindings
                        )*
                    };
                );
            }

            #allow_clippy
            impl<
                'stabby_vt_lt, #(#trait_lts,)*
                #(#dyntrait_types,)*
                #(#trait_types,)*
                #(#trait_consts,)*
            > #st::vtable::CompoundVt<'stabby_vt_lt> for dyn #trait_id <#(#unbound_trait_lts,)* #(#unbound_trait_types,)* #(#unbound_trait_consts,)* #(#trait_to_vt_bindings,)* > where #(#vt_bounds)* {
                #[doc = #vt_doc]
                type Vt<StabbyNextVtable> = #st::vtable::VTable<
                    #vt_signature,
                    StabbyNextVtable>;
            }

            #allow_clippy
            #[doc = #vt_doc]
            #vis trait #traitid_dyn<
                #(#trait_lts,)*
                StabbyTransitiveDerefN,
                #(#dyntrait_types,)*
                #(#trait_types,)*
                #(#trait_consts,)*
            > where #(#vt_bounds)* {
                #(
                    #[doc = #vt_doc]
                    type #sdts #sdtbounds;
                )*
                #(
                    #[doc = #vt_doc]
                    #fns;
                )*
            }

            #allow_clippy
            impl<
                'stabby_vt_lt,
                #(#trait_lts,)*
                StabbyVtProvider: #st::vtable::TransitiveDeref<
                    #vt_signature,
                    StabbyTransitiveDerefN
                    > + Copy,
                StabbyTransitiveDerefN,
                #(#dyntrait_types,)*
                #(#trait_types,)*
                #(#trait_consts,)*
            >
            #traitid_dyn <
                #(#unbound_trait_lts,)*
                StabbyTransitiveDerefN,
                #(#dyntrait_types,)*
                #(#unbound_trait_types,)*
                #(#unbound_trait_consts,)*
            >
            for #st::DynRef<'_, StabbyVtProvider> where #(#vt_bounds)*
            {
                #(
                    #[doc = #vt_doc]
                    type #trait_to_vt_bindings;
                )*
                #(
                    #[doc = #vt_doc]
                    #fns {
                        unsafe{(self.vtable().tderef().#fn_ids.as_ref_unchecked())(self.ptr(), ::core::marker::PhantomData, #fn_args)}
                    }
                )*
            }

            #allow_clippy
            impl<
            'stabby_vt_lt,
                #(#trait_lts,)*
                StabbyPtrProvider: #st::IPtrOwned + #st::IPtr,
                StabbyVtProvider: #st::vtable::HasDropVt + Copy + #st::vtable::TransitiveDeref<
                    #vt_signature,
                    StabbyTransitiveDerefN
                    >,
                StabbyTransitiveDerefN,
                #(#dyntrait_types,)*
                #(#trait_types,)*
                #(#trait_consts,)*
            >
            #traitid_dyn <
                #(#unbound_trait_lts,)*
                StabbyTransitiveDerefN,
                #(#dyntrait_types,)*
                #(#unbound_trait_types,)*
                #(#unbound_trait_consts,)*
            >
            for #st::Dyn<'_, StabbyPtrProvider, StabbyVtProvider> where #(#vt_bounds)*
            {
                #(
                    #[doc = #vt_doc]
                    type #trait_to_vt_bindings;
                )*
                #(
                    #[doc = #vt_doc]
                    #fns {
                        unsafe{(self.vtable().tderef().#fn_ids.as_ref_unchecked())(self.ptr().as_ref(), ::core::marker::PhantomData, #fn_args)}
                    }
                )*
            }


            #allow_clippy
            #[doc = #vt_doc]
            #vis trait #traitid_dynmut<
                #(#trait_lts,)*
                StabbyTransitiveDerefN,
                #(#dyntrait_types,)*
                #(#trait_types,)*
                #(#trait_consts,)*
            >: #traitid_dyn <
                #(#unbound_trait_lts,)*
                StabbyTransitiveDerefN,
                #(#dyntrait_types,)*
                #(#unbound_trait_types,)*
                #(#unbound_trait_consts,)*
            > where #(#vt_bounds)* {
                #(
                    #[doc = #vt_doc]
                    #mut_fns;
                )*
            }


            #allow_clippy
            impl<
                'stabby_vt_lt,
                #(#trait_lts,)*
                StabbyPtrProvider,
                StabbyVtProvider,
                StabbyTransitiveDerefN,
                #(#dyntrait_types,)*
                #(#trait_types,)*
                #(#trait_consts,)*
            >
            #traitid_dynmut <
                #(#unbound_trait_lts,)*
                StabbyTransitiveDerefN,
                #(#dyntrait_types,)*
                #(#unbound_trait_types,)*
                #(#unbound_trait_consts,)*
            >
            for #st::Dyn<'_, StabbyPtrProvider, StabbyVtProvider> where
                StabbyPtrProvider: #st::IPtrOwned + #st::IPtrMut,
                StabbyVtProvider: #st::vtable::HasDropVt + Copy + #st::vtable::TransitiveDeref<
                #vt_signature,
                StabbyTransitiveDerefN
                >,
                #(#vt_bounds)*
            {
                #(
                    #[doc = #vt_doc]
                    #mut_fns {
                        // SAFETY: We simply observe the internals of an unsafe `stabby::abi::StableLike`
                        unsafe {(self.vtable().tderef().#mut_fn_ids.as_ref_unchecked())((*self.ptr_mut()).as_mut(), ::core::marker::PhantomData, #mut_fn_args)}
                    }
                )*
            }
        }
    }
}

#[derive(Clone)]
enum Ty {
    SelfReferential(Box<Self>),
    Path {
        segment: Ident,
        arguments: Arguments,
        next: Option<Box<Self>>,
    },
    LeadingColon {
        next: Box<Self>,
    },
}
impl PartialEq for Ty {
    fn eq(&self, other: &Self) -> bool {
        true
    }
}
#[derive(Clone)]
enum Arguments {
    None,
    AngleBracketed { generics: Vec<()> },
}
impl quote::ToTokens for Ty {
    fn to_tokens(&self, tokens: &mut TokenStream) {
    }
}
impl Ty {
    fn from_iter<'a, T: Iterator<Item = &'a PathSegment> + ExactSizeIterator>(mut iter: T) -> Self {
        todo!()
    }
}
impl<'a> From<&'a Type> for Ty {
    fn from(value: &'a Type) -> Self {
        todo!()
    }
}
