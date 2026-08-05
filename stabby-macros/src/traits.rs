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

use core::panic;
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
    utils::{IGenerics, Unbound},
    SupportedTypeParamBound,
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
    fn from(
        (
            syn::ItemTrait {
                vis,
                ident,
                generics,
                brace_token: _,
                items,
                attrs,
                ..
            },
            checked,
        ): (&'a mut syn::ItemTrait, bool),
    ) -> Self {
        /*
        let mut this = DynTraitDescription {
            ident,
            vis,
            generics,
            functions: Vec::new(),
            mut_functions: Vec::new(),
            bounds: Default::default(),
            vt_attrs: Vec::new(),
            self_dependent_types: Default::default(),
            check_bounds: checked,
        };
        attrs.retain(|attr| {
            let mut path_segments = attr.path().segments.iter();
            if path_segments.next().map_or(true, |s| s.ident != "stabby") {
                return true;
            }
            if path_segments.next().map_or(true, |s| s.ident != "vt_attr") {
                return true;
            }
            let vt_attr = syn::parse2::<SubAttr>(attr.meta.to_token_stream()).unwrap();
            this.vt_attrs.push(vt_attr.inner);
            false
        });
        for item in items {
            match item {
                syn::TraitItem::Fn(method) => {
                    let TraitItemFn {
                        sig:
                            Signature {
                                asyncness,
                                unsafety,
                                ident,
                                generics,
                                inputs,
                                variadic,
                                output,
                                abi,
                                ..
                            },
                        ..
                    } = method;
                    if asyncness.is_some() {
                        panic!("stabby doesn't support async functions");
                    }
                    if variadic.is_some() {
                        panic!("stabby doesn't support variadics");
                    }
                    if generics
                        .params
                        .iter()
                        .any(|g| !matches!(g, syn::GenericParam::Lifetime(_)))
                    {
                        panic!("generic methods are not trait object safe")
                    }
                    let abi = match abi {
                        Some(syn::Abi { name: None, .. }) => {
                            quote!(extern "C")
                        }
                        Some(syn::Abi {
                            name: Some(name), ..
                        }) if [
                            "C", "system", "stdcall", "aapcs", "cdecl", "fastcall", "win64",
                            "sysv64", "C-unwind", "system-unwind"
                        ]
                        .contains(&name.value().as_str()) =>
                        {
                            quote!(#abi)
                        }
                        _ => panic!("stabby trait functions must use a stable calling convention, `{ident}` doesn't"),
                    };
                    let mut inputs = inputs.iter();
                    let receiver = match inputs.next() {
                        Some(syn::FnArg::Receiver(Receiver {
                            reference: Some(reference),
                            mutability,
                            self_token,
                            colon_token,
                            ty,
                            attrs,
                        })) => Receiver {
                            reference: Some(reference.clone()),
                            mutability: *mutability,
                            self_token: *self_token,
                            attrs: attrs.clone(),
                            colon_token: *colon_token,
                            ty: ty.clone(),
                        },
                        _ => panic!(
                            "methods must take &self or &mut self as first arg to be trait safe"
                        ),
                    };
                    let inputs = inputs.map(|input| match input {
                        syn::FnArg::Typed(PatType { ty, .. }) => ty.as_ref().into(),
                        _ => panic!("Receivers are only legal in first argument position"),
                    });
                    (if receiver.mutability.is_some() {
                        &mut this.mut_functions
                    } else {
                        &mut this.functions
                    })
                    .push(DynTraitFn {
                        ident,
                        generics,
                        unsafety: *unsafety,
                        abi,
                        receiver,
                        inputs: inputs.collect(),
                        output: if let syn::ReturnType::Type(_, ty) = output {
                            Some(ty.as_ref().into())
                        } else {
                            None
                        },
                    })
                }
                syn::TraitItem::Type(ty) => {
                    let TraitItemType {
                        ident,
                        generics,
                        bounds,
                        type_token: _,
                        semi_token: _,
                        colon_token: _,
                        attrs: _,
                        default: _,
                    } = ty;
                    let ty = Ty::Path {
                        segment: ident.clone(),
                        arguments: if generics.params.is_empty() {
                            Arguments::None
                        } else {
                            Arguments::AngleBracketed {
                                generics: generics
                                    .params
                                    .iter()
                                    .map(|g| match g {
                                        syn::GenericParam::Lifetime(_) => todo!("GALs are not supported YET"),
                                        syn::GenericParam::Type(_)
                                        | syn::GenericParam::Const(_) => {
                                            panic!("stabby dyn-traits do not support GATs, except for lifetimes")
                                        }
                                    })
                                    .collect(),
                            }
                        },
                        next: None,
                    };
                    for bound in bounds {
                        let target = Ty::SelfReferential(Box::new(ty.clone()));
                        match bound.clone().into() {
                            SupportedTypeParamBound::Trait(syn::TraitBound {
                                lifetimes,
                                path:
                                    syn::Path {
                                        leading_colon,
                                        segments,
                                    },
                                ..
                            }) => {
                                let mut bound = Ty::from_iter(segments.iter());
                                if leading_colon.is_some() {
                                    bound = Ty::LeadingColon {
                                        next: Box::new(bound),
                                    };
                                }
                                this.bounds.push(DynTraitBound {
                                    target,
                                    lifetimes: lifetimes.clone(),
                                    bound: Ok(bound),
                                })
                            }
                            SupportedTypeParamBound::Lifetime(l) => {
                                this.bounds.push(DynTraitBound {
                                    target,
                                    lifetimes: None,
                                    bound: Err(l.clone()),
                                })
                            }
                        }
                    }
                    this.self_dependent_types.push(ty);
                }
                syn::TraitItem::Const(_) => panic!("associated consts are not trait object safe"),
                syn::TraitItem::Macro(_) => panic!("stabby can't see through macros in traits"),
                syn::TraitItem::Verbatim(tt) => {
                    panic!("stabby failed to parse this token stream {}", tt)
                }
                _ => panic!("unexpected element in trait"),
            }
        }
        this.self_dependent_types.extend(
            this.functions
                .iter()
                .chain(&this.mut_functions)
                .flat_map(|f| f.self_dependent_types()),
        );
        this
        */
        todo!()
    }
}
impl DynTraitFn<'_> {
    fn self_dependent_types(&self) -> Vec<Ty> {
        todo!()
    }

    fn stability_cond(&self, self_dependents: &SelfDependentTypes) -> TokenStream {
        todo!()
    }
    fn field_signature(&self, self_dependents: &SelfDependentTypes) -> TokenStream {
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
    // some kind of slowdown??
    fn where_clauses(&self) -> TokenStream {
        /*
        let mut acc = quote! {};
        let Some(where_clause) = &self.generics.where_clause else {
            return acc;
        };
        for clause in &where_clause.predicates {
            acc = match clause {
                syn::WherePredicate::Type(syn::PredicateType {
                    lifetimes,
                    bounded_ty,
                    colon_token: _,
                    bounds,
                }) => {
                    let unselfed_target = self.self_dependent_types.unselfed(&bounded_ty.into());
                    if let Some(lifetimes) = lifetimes {
                        acc = quote! {unselfed_target: #lifetimes, #acc};
                    }
                    for bound in bounds.iter() {
                        match bound.clone().into() {
                            SupportedTypeParamBound::Trait(syn::TraitBound {
                                paren_token: _,
                                modifier,
                                lifetimes,
                                path,
                            }) => {
                                let path = self.self_dependent_types.unselfed(
                                    &(&syn::Type::Path(syn::TypePath {
                                        qself: None,
                                        path: path.clone(),
                                    }))
                                        .into(),
                                );
                                acc = quote! {#unselfed_target: #modifier #lifetimes #path, #acc}
                            }
                            SupportedTypeParamBound::Lifetime(lifetime) => {
                                acc = quote! {#unselfed_target: #lifetime, #acc}
                            }
                        }
                    }
                    acc
                }
                syn::WherePredicate::Lifetime(predicate_lifetime) => {
                    quote!(#predicate_lifetime, #acc)
                }
                other => panic!("stabby doesn't support the following WherePredicate: {other:?}"),
            }
        }
        acc
        */
        todo!()
    }
    // i think this is the one
    fn vtable(&self) -> TokenStream {
        // /*
        let st = crate::tl_mod();
        let vtid = self.vtid();
        let vis = self.vis;
        let vt_generics = self.vt_generics::<true>();
        let nbvt_generics = self.vt_generics::<false>();
        let vt_attrs = &self.vt_attrs;
        let mut vt_bounds = self
            .bounds
            .iter()
            .map(
                |DynTraitBound {
                     target,
                     lifetimes,
                     bound,
                 }| {
                    let target = self.self_dependent_types.unselfed(target);
                    match bound {
                        Ok(bound) => {
                            let bound = self.self_dependent_types.unselfed(bound);
                            quote!(#target: #lifetimes #bound,)
                        }
                        Err(l) => quote!(#target: #l),
                    }
                },
            )
            .chain(self.generics.lifetimes().filter_map(
                |syn::LifetimeParam {
                     lifetime,
                     bounds,
                     colon_token,
                     attrs: _,
                 }| {
                    colon_token.map(|colon_token| quote!(#lifetime #colon_token #bounds, ))
                },
            ))
            .collect::<Vec<_>>();
        vt_bounds.push(self.where_clauses());
        let fns = &self.functions;
        let mut_fns = &self.mut_functions;
        let fn_args = fns
            .iter()
            .map(|f| {
                let mut r = quote!();
                for i in 0..f.inputs.len() {
                    let id = quote::format_ident!("_{i}");
                    r = quote!(#r #id,)
                }
                r
            })
            .collect::<Vec<_>>();
        let mut_fn_args = mut_fns
            .iter()
            .map(|f| {
                let mut r = quote!();
                for i in 0..f.inputs.len() {
                    let id = quote::format_ident!("_{i}");
                    r = quote!(#r #id,)
                }
                r
            })
            .collect::<Vec<_>>();
        let fn_ids = fns.iter().map(|f| f.ident).collect::<Vec<_>>();
        let mut_fn_ids = mut_fns.iter().map(|f| f.ident).collect::<Vec<_>>();
        let mut all_fn_ids = fn_ids.clone();
        all_fn_ids.extend(mut_fn_ids.iter().copied());
        let all_fn_fts = self
            .functions
            .iter()
            .chain(&self.mut_functions)
            .map(|f| f.field_signature(&self.self_dependent_types))
            .collect::<Vec<_>>();
        let all_fn_conds = self
            .functions
            .iter()
            .chain(&self.mut_functions)
            .map(|f| f.stability_cond(&self.self_dependent_types));
        let all_stabled_fns = all_fn_conds.zip(all_fn_fts).map(|(cond, fn_ft)| {
            let ret = quote!(#st::StableLike<#fn_ft, &'static ()>);
            if self.check_bounds {
                quote!(#st::StableIf<#ret, #cond>)
            } else {
                ret
            }
        });
        let trait_id = self.ident;
        let trait_generics = &self.generics.params;
        let trait_lts = trait_generics.lifetimes().collect::<Vec<_>>();
        let trait_types = trait_generics.types().collect::<Vec<_>>();
        let trait_consts = trait_generics.consts().collect::<Vec<_>>();
        let unbound_trait_lts = trait_generics.lifetimes().unbound().collect::<Vec<_>>();
        let unbound_trait_types = trait_generics.types().unbound().collect::<Vec<_>>();
        let unbound_trait_consts = trait_generics.consts().unbound().collect::<Vec<_>>();
        let dyntrait_types = self
            .self_dependent_types
            .unselfed_iter()
            .collect::<Vec<_>>();
        let sdts: &[_] = &self.self_dependent_types;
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
        let trait_to_vt_bindings = self
            .self_dependent_types
            .iter()
            .enumerate()
            .map(|(n, gen)| {
                let binding = SelfDependentTypes::unselfed_n(n);
                quote!(#gen = #binding)
            })
            .collect::<Vec<_>>();

        let vt_signature = quote! {
            #vtid <
                        'stabby_vt_lt,
                        #(#unbound_trait_lts,)*
                        #(#dyntrait_types,)*
                        #(#unbound_trait_types,)*
                    >
        };
        let self_as_trait = quote!(<StabbyArbitraryType as #trait_id <#(#unbound_trait_lts,)* #(#unbound_trait_types,)* #(#unbound_trait_consts,)*>>);
        let traitid_dyn = quote::format_ident!("{}Dyn", trait_id);
        let traitid_dynmut = quote::format_ident!("{}DynMut", trait_id);

        let vt_doc = format!("An stabby-generated item for [`{}`]", trait_id);
        let mut vtable_decl = quote! {
            #(#[#vt_attrs])*
            #vis struct #vtid <'stabby_vt_lt, #vt_generics > where #(#vt_bounds)* {
                #(
                    #[doc = #vt_doc]
                    pub #all_fn_ids: #all_stabled_fns,
                )*
            }
        };

        let all_fn_bindings = fns
            .iter()
            .chain(mut_fns)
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
        let all_fn_ids_str = all_fn_ids
            .iter()
            .map(|id| id.to_string())
            .collect::<Vec<_>>();
        vtable_decl = crate::stabby(proc_macro::TokenStream::new(), vtable_decl.into()).into();
        let allow_clippy = quote!(
            #[allow(unknown_lints)]
            #[allow(clippy::multiple_bound_locations)]
        );
        // /*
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
        // */
        // todo!()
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
