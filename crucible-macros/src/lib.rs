//! Proc-macro support for the [`crucible`](https://docs.rs/crucible) Soroban testing framework.
//!
//! This crate provides the [`#[fixture]`][macro@fixture] attribute macro and the
//! [`#[derive(Fixture)]`][macro@Fixture] derive macro used to reduce boilerplate
//! in Soroban contract test setups. They are re-exported from the main `crucible`
//! crate under the `derive` feature (enabled by default), so you normally import
//! them as:
//!
//! ```rust,ignore
//! use crucible::fixture;
//! ```

use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, Data, DeriveInput, Error, Fields, Meta};

/// Marks a struct as a reusable test fixture.
///
/// This attribute macro does three things:
///
/// 1. **Auto-derives [`Debug`]** — adds `#[derive(Debug)]` to the struct if it is not
///    already present, so fixture values can be printed in test failure output.
///
/// 2. **Injects `reset(&mut self)`** — generates a method that calls `Self::setup()` and
///    assigns the result to `*self`, allowing a fixture to be cheaply reset to its initial
///    state at any point inside a test.
///
/// 3. **Resolves the dependency graph** — records the fixtures named in
///    `requires` and generates a `setup_deps()` constructor that builds them,
///    so a suite composes shared environments instead of duplicating setup.
///
/// # Requirements
///
/// The annotated struct **must** have a user-supplied `impl` block containing:
///
/// ```rust,ignore
/// pub fn setup() -> Self { /* ... */ }
/// ```
///
/// If `setup()` is absent the code will not compile; the compiler will emit an error
/// indicating that no associated function `setup` was found on the type.
///
/// # Dependency composition
///
/// A fixture declares what it builds on with `requires`:
///
/// ```rust,ignore
/// #[fixture(requires = [TokenFixture, OracleFixture])]
/// pub struct DexFixture {
///     pub token: TokenFixture,
///     pub oracle: OracleFixture,
/// }
///
/// impl DexFixture {
///     pub fn setup() -> Self {
///         // Builds each dependency, in declaration order.
///         let (token, oracle) = Self::setup_deps();
///         Self { token, oracle }
///     }
/// }
/// ```
///
/// Alongside `setup_deps()`, the macro generates a `DEPENDENCY_COUNT` constant
/// and a `FixtureDeps` implementation whose `DEPENDENCY_NAMES` lists the
/// required fixtures.
///
/// ## Cycle detection
///
/// A circular dependency is rejected at compile time. A fixture that names
/// itself produces a diagnostic identifying it directly; a longer cycle is
/// caught by the generated acyclicity bound, which the compiler reports as an
/// overflow evaluating `AcyclicFixture` for the fixtures in the loop.
///
/// # Generated code
///
/// Given:
///
/// ```rust,ignore
/// #[fixture]
/// pub struct CounterFixture {
///     pub count: u32,
/// }
/// ```
///
/// The macro expands to (approximately):
///
/// ```rust,ignore
/// #[derive(Debug)]
/// pub struct CounterFixture {
///     pub count: u32,
/// }
///
/// impl CounterFixture {
///     /// Resets the fixture to its initial state by calling [`Self::setup()`].
///     pub fn reset(&mut self) {
///         *self = Self::setup();
///     }
///
///     pub const DEPENDENCY_COUNT: usize = 0;
/// }
/// ```
///
/// # Examples
///
/// ```rust,ignore
/// use crucible::prelude::*;
///
/// #[fixture]
/// pub struct CounterFixture {
///     pub count: u32,
/// }
///
/// impl CounterFixture {
///     pub fn setup() -> Self {
///         Self { count: 0 }
///     }
/// }
///
/// let mut f = CounterFixture::setup();
/// assert_eq!(f.count, 0);
///
/// f.count = 42;
/// f.reset();
/// assert_eq!(f.count, 0); // reset() calls setup() and replaces self
/// ```
#[proc_macro_attribute]
pub fn fixture(args: TokenStream, input: TokenStream) -> TokenStream {
    let mut ast = match syn::parse::<DeriveInput>(input) {
        Ok(ast) => ast,
        Err(err) => return err.to_compile_error().into(),
    };

    let args2 = proc_macro2::TokenStream::from(args);
    let requires = match parse_fixture_args(args2) {
        Ok(requires) => requires,
        Err(err) => return item_with_error(ast, err),
    };

    // Only structs are supported.
    if !matches!(ast.data, Data::Struct(_)) {
        let err = Error::new_spanned(&ast.ident, "#[fixture] can only be applied to structs");
        return item_with_error(ast, err);
    }

    let ident = ast.ident.clone();

    // A fixture that requires itself is a cycle of length one, which is
    // detectable from this item alone.
    for dependency in &requires {
        if dependency.is_ident(&ident) || ident == normalize_path_name(dependency) {
            let err = Error::new_spanned(
                dependency,
                format!(
                    "circular fixture dependency: `{ident}` requires itself\n\
                     note: a fixture cannot appear in its own `requires` list"
                ),
            );
            return item_with_error(ast, err);
        }
    }

    if let Some(duplicate) = first_duplicate(&requires) {
        let err = Error::new_spanned(
            duplicate,
            format!(
                "duplicate fixture dependency: `{}` is required more than once",
                normalize_path_name(duplicate)
            ),
        );
        return item_with_error(ast, err);
    }

    // Add #[derive(Debug)] if the user has not already derived it.
    let has_debug = match has_derive(&ast.attrs, "Debug") {
        Ok(has_debug) => has_debug,
        Err(err) => return item_with_error(ast, err),
    };
    if !has_debug {
        let debug_attr: syn::Attribute = syn::parse_quote!(#[derive(Debug)]);
        ast.attrs.push(debug_attr);
    }

    let (impl_generics, ty_generics, where_clause) = ast.generics.split_for_impl();
    let dependency_graph = dependency_graph_impl(&ident, &ast.generics, &requires);

    let expanded = quote! {
        #ast

        impl #impl_generics #ident #ty_generics #where_clause {
            /// Resets the fixture to its initial state by calling [`Self::setup()`].
            ///
            /// This is a convenience shorthand for `*self = Self::setup()`.  Use it to
            /// restore a clean environment between logical sections of a single test.
            ///
            /// # Compile error
            ///
            /// If you see a compiler error pointing here, add a `pub fn setup() -> Self`
            /// associated function to the struct's `impl` block.
            pub fn reset(&mut self) {
                *self = Self::setup();
            }
        }

        #dependency_graph
    };

    expanded.into()
}

fn item_with_error(item: DeriveInput, err: Error) -> TokenStream {
    let compile_error = err.to_compile_error();
    quote! {
        #item
        #compile_error
    }
    .into()
}

/// Parses the `#[fixture]` argument list.
///
/// The only supported form is `requires = [Path, ...]`; a bare `#[fixture]`
/// yields an empty dependency list.
fn parse_fixture_args(args: proc_macro2::TokenStream) -> Result<Vec<syn::Path>, Error> {
    if args.is_empty() {
        return Ok(Vec::new());
    }

    let meta: syn::Meta = syn::parse2(args.clone()).map_err(|mut err| {
        err.combine(Error::new_spanned(
            &args,
            "#[fixture] takes no arguments other than `requires = [..]`",
        ));
        err
    })?;

    let syn::Meta::NameValue(name_value) = meta else {
        let mut err = Error::new_spanned(
            &args,
            "#[fixture] takes no arguments other than `requires = [..]`",
        );
        err.combine(Error::new_spanned(
            &args,
            "note: expected syntax is `#[fixture(requires = [FixtureA, FixtureB])]`",
        ));
        return Err(err);
    };

    if !name_value.path.is_ident("requires") {
        let mut err = Error::new_spanned(
            &name_value.path,
            format!(
                "#[fixture] takes no arguments other than `requires = [..]`, found `{}`",
                normalize_path_name(&name_value.path)
            ),
        );
        err.combine(Error::new_spanned(
            &name_value.path,
            "note: expected syntax is `#[fixture(requires = [..])]`",
        ));
        return Err(err);
    }

    let syn::Expr::Array(array) = &name_value.value else {
        let mut err = Error::new_spanned(
            &name_value.value,
            "`requires` expects a list of fixture types, as in `requires = [TokenFixture, OracleFixture]`",
        );
        err.combine(Error::new_spanned(
            &name_value.value,
            "note: expected an array of fixture type names enclosed in `[...]`",
        ));
        return Err(err);
    };

    let mut errors: Option<Error> = None;
    let mut paths = Vec::new();

    for element in &array.elems {
        match element {
            syn::Expr::Path(path) => paths.push(path.path.clone()),
            other => {
                let mut err = Error::new_spanned(
                    other,
                    "each entry in `requires` must be a fixture type name",
                );
                err.combine(Error::new_spanned(
                    other,
                    "note: expected a type path (e.g. `TokenFixture` or `path::to::Fixture`)",
                ));
                match &mut errors {
                    Some(e) => e.combine(err),
                    None => errors = Some(err),
                }
            }
        }
    }

    if let Some(err) = errors {
        return Err(err);
    }

    Ok(paths)
}

/// Returns the first path that appears more than once in `paths`.
fn first_duplicate(paths: &[syn::Path]) -> Option<&syn::Path> {
    for (index, path) in paths.iter().enumerate() {
        let name = normalize_path_name(path);
        if paths[..index]
            .iter()
            .any(|prior| normalize_path_name(prior) == name)
        {
            return Some(path);
        }
    }
    None
}

/// Returns the canonical identity string for a dependency path.
///
/// Normalizes paths by their trailing identifier so that unqualified paths like
/// `TokenFixture` and qualified paths like `crate::fixtures::TokenFixture` are
/// recognized as identical types during duplicate and cycle detection.
fn normalize_path_name(path: &syn::Path) -> String {
    path.segments
        .last()
        .map(|segment| segment.ident.to_string())
        .unwrap_or_default()
}

/// Renders a path as the `::`-joined source text of its segments.
#[allow(dead_code)]
fn path_name(path: &syn::Path) -> String {
    path.segments
        .iter()
        .map(|segment| segment.ident.to_string())
        .collect::<Vec<_>>()
        .join("::")
}

/// Generates the dependency-graph wiring for a fixture.
///
/// Emits three things:
///
/// 1. A [`FixtureDeps`] impl naming the fixture's direct dependencies, which is
///    what makes the graph visible to the compiler.
/// 2. A `setup_deps()` constructor returning each dependency already set up, so
///    a `setup()` implementation composes rather than duplicating the wiring.
/// 3. An acyclicity obligation: the fixture asserts that each dependency's
///    *own* dependency closure is well-formed. A cycle makes that requirement
///    refer back to the fixture itself, which the compiler rejects as an
///    infinitely recursive obligation rather than accepting silently.
fn dependency_graph_impl(
    ident: &syn::Ident,
    generics: &syn::Generics,
    requires: &[syn::Path],
) -> proc_macro2::TokenStream {
    let (impl_generics, ty_generics, where_clause) = generics.split_for_impl();

    let deps_tuple = quote! { (#(#requires,)*) };
    let deps_setup =
        quote! { (#(<#requires as crucible_fixture_graph::FixtureDeps>::setup_checked(),)*) };
    let dep_count = requires.len();
    let dep_names = requires.iter().map(normalize_path_name);

    // Each dependency must itself be acyclic before this fixture can be, so a
    // cycle becomes an obligation with no base case and the compiler rejects it
    // rather than accepting a graph that could never be constructed.
    let acyclic_bounds = requires.iter().map(|dependency| {
        quote! { #dependency: crucible_fixture_graph::AcyclicFixture }
    });

    // Fully qualified type equality assertions in the generated AcyclicFixture trait
    // implementation. Forces the compiler to verify that each dependency path resolves
    // to a concrete type implementing AcyclicFixture, preventing cycles introduced
    // by path aliases or re-exports.
    let type_assertions = requires.iter().map(|dep| {
        quote! {
            const _: fn() = || {
                fn _assert_acyclic<T: ?Sized + crucible_fixture_graph::AcyclicFixture>() {}
                _assert_acyclic::<#dep>();
            };
        }
    });

    quote! {
        #[doc(hidden)]
        #[allow(non_snake_case, unused_imports)]
        const _: () = {
            impl #impl_generics crucible_fixture_graph::FixtureDeps for #ident #ty_generics #where_clause {
                type Deps = #deps_tuple;

                const DEPENDENCY_NAMES: &'static [&'static str] = &[#(#dep_names),*];

                fn setup_checked() -> Self {
                    Self::setup()
                }
            }

            impl #impl_generics crucible_fixture_graph::AcyclicFixture for #ident #ty_generics
            where
                #(#acyclic_bounds,)*
                #where_clause
            {
            }

            #(#type_assertions)*
        };

        impl #impl_generics #ident #ty_generics #where_clause {
            /// Number of fixtures this one directly requires.
            pub const DEPENDENCY_COUNT: usize = #dep_count;

            /// Sets up every fixture named in `requires`, in declaration order.
            ///
            /// Use this inside `setup()` to compose shared environments instead
            /// of repeating their wiring:
            ///
            /// ```ignore
            /// pub fn setup() -> Self {
            ///     let (token, oracle) = Self::setup_deps();
            ///     Self { token, oracle }
            /// }
            /// ```
            pub fn setup_deps() -> #deps_tuple
            where
                Self: crucible_fixture_graph::AcyclicFixture,
            {
                #deps_setup
            }
        }
    }
}

/// Returns `true` if any `#[derive(...)]` attribute in `attrs` lists the given `name`.
fn has_derive(attrs: &[syn::Attribute], name: &str) -> Result<bool, Error> {
    let mut found = false;
    for attr in attrs {
        if !attr.path().is_ident("derive") {
            continue;
        }
        let paths = attr.parse_args_with(
            syn::punctuated::Punctuated::<syn::Path, syn::Token![,]>::parse_terminated,
        )?;
        if paths.is_empty() {
            return Err(Error::new_spanned(
                attr,
                "derive attribute must name at least one macro",
            ));
        }
        if paths.iter().any(|path| path.is_ident(name)) {
            found = true;
        }
    }
    Ok(found)
}

/// Derive macro for generating typed contract client wrappers in test fixtures.
///
/// This derive macro can be applied to a struct to automatically generate a
/// `setup()` method that initializes the fixture fields. It supports
/// auto-wiring contract clients via the `#[contract_client(contract = T)]`
/// field attribute.
///
/// # Requirements
///
/// The struct must have an `env: MockEnv` field. Derive `Debug` separately if
/// its fields support it; generated contract clients may not implement `Debug`.
///
/// # Example
///
/// ```rust,ignore
/// use crucible_macros::Fixture;
/// use crucible::prelude::*;
///
/// #[derive(Fixture)]
/// struct DexFixture {
///     env: MockEnv,
///     #[contract_client(contract = AmmPool)]
///     pool_client: AmmPoolClient,
/// }
/// ```
///
/// This expands to a `setup()` method that creates the `MockEnv` and wires
/// the `pool_client` using `env.contract_id::<AmmPool>()`.
#[proc_macro_derive(Fixture, attributes(contract_client))]
pub fn fixture_derive(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    match expand_fixture_derive(input) {
        Ok(tokens) => tokens.into(),
        Err(err) => err.to_compile_error().into(),
    }
}

fn expand_fixture_derive(input: DeriveInput) -> Result<proc_macro2::TokenStream, Error> {
    let name = input.ident.clone();

    // Validate derive-list syntax rather than silently treating parse failures
    // as if `Debug` were absent.
    let _has_debug = has_derive(&input.attrs, "Debug")?;

    let mut contract_types = Vec::new();
    let mut field_bindings = Vec::new();
    let mut field_inits = Vec::new();
    let mut has_env = false;
    // Hygienic temporary for the generated MockEnv so a caller-side `env`
    // binding cannot accidentally shadow or collide with the macro injection.
    let env_ident = syn::Ident::new("__crucible_env", proc_macro2::Span::mixed_site());

    let Data::Struct(data) = &input.data else {
        return Err(Error::new_spanned(
            &name,
            "#[derive(Fixture)] can only be applied to structs",
        ));
    };
    let Fields::Named(fields) = &data.fields else {
        return Err(Error::new_spanned(
            &name,
            "#[derive(Fixture)] requires a struct with named fields",
        ));
    };

    for field in &fields.named {
        let field_name = field.ident.as_ref().expect("named struct field");
        let field_ty = &field.ty;

        if field_name == "env" {
            has_env = true;
            continue;
        }

        let mut contract_ty = None;
        for attr in &field.attrs {
            if !attr.path().is_ident("contract_client") {
                continue;
            }

            let mut found_contract = false;
            let metas = attr.parse_args_with(
                syn::punctuated::Punctuated::<syn::Meta, syn::Token![,]>::parse_terminated,
            )?;
            for meta in metas {
                match meta {
                    Meta::NameValue(name_value) if name_value.path.is_ident("contract") => {
                        if contract_ty.is_some() {
                            return Err(Error::new_spanned(
                                name_value,
                                "duplicate `contract` argument in `#[contract_client]`",
                            ));
                        }
                        let contract_path = match name_value.value {
                            syn::Expr::Path(expr_path) => expr_path.path,
                            other => {
                                return Err(Error::new_spanned(
                                    other,
                                    "`contract` must be a type path, e.g. `contract = MyContract`",
                                ));
                            }
                        };
                        contract_ty = Some(contract_path);
                        found_contract = true;
                    }
                    other => {
                        return Err(Error::new_spanned(
                            other,
                            "expected `contract = Type` in `#[contract_client(...)]`",
                        ));
                    }
                }
            }

            if !found_contract {
                return Err(Error::new_spanned(
                    attr,
                    "`#[contract_client]` requires `contract = Type`",
                ));
            }
        }

        if let Some(contract_ty) = contract_ty {
            contract_types.push(contract_ty.clone());
            field_bindings.push(quote! {
                let #field_name = <#field_ty>::new(
                    #env_ident.inner(),
                    &#env_ident.contract_id::<#contract_ty>()
                );
            });
            field_inits.push(quote! { #field_name, });
        } else {
            field_bindings.push(quote! {
                let #field_name = ::core::default::Default::default();
            });
            field_inits.push(quote! { #field_name, });
        }
    }

    if !has_env {
        return Err(Error::new_spanned(
            name,
            "#[derive(Fixture)] requires an `env: MockEnv` field",
        ));
    }

    let with_contracts = contract_types
        .iter()
        .map(|ty| quote! { .with_contract::<#ty>() });
    let env_init = quote! { ::crucible::MockEnv::builder() #(#with_contracts)* .build() };

    // A derive macro only *adds* items; re-emitting the struct would define it
    // twice. `Debug` likewise cannot be injected from a derive, so the field
    // walk below reads the original input rather than a rewritten copy.
    Ok(quote! {
        impl #name {
            /// Creates a new instance with all fields initialized.
            ///
            /// This method is generated by the `#[derive(Fixture)]` macro. It creates
            /// a fresh `MockEnv` and wires all `#[contract_client]` fields. Other
            /// fields (besides `env`) are set to their `Default` value.
            pub fn setup() -> Self {
                let #env_ident = #env_init;
                // Fields are bound before the struct literal so `env` is still
                // borrowable while the contract clients are built.
                #(#field_bindings)*
                Self {
                    env: #env_ident,
                    #(#field_inits)*
                }
            }
        }
    })
}

/// Turns a function into a property-based fuzz test.
///
/// The annotated function's parameters are treated as *generated* inputs: the
/// macro emits a `#[test]` that runs the body against many random values and,
/// when the body panics, shrinks the input to a minimal reproducing case before
/// reporting it.
///
/// Every parameter type must implement [`crucible::quickcheck::Arbitrary`],
/// which is provided for the integer primitives, `bool`, `char`, `String`,
/// `Option<T>`, `Vec<T>`, tuples, and the Soroban-bounded newtypes such as
/// `SorobanAmount`.
///
/// # Arguments
///
/// * `cases = N` — number of inputs to generate (default 256).
/// * `shrink = N` — maximum shrink steps (default 1024).
/// * `seed = N` — fix the seed, making the run fully reproducible.
/// * `size = N` — soft budget bounding generated collection lengths (default 32).
/// * `max_depth = N` — recursion depth cap for nested generators (default 8).
///
/// Unset arguments fall back to the `CRUCIBLE_QUICKCHECK_CASES`,
/// `CRUCIBLE_QUICKCHECK_SHRINK`, `CRUCIBLE_QUICKCHECK_SEED` and
/// `CRUCIBLE_QUICKCHECK_MAX_DEPTH` environment variables, then to the defaults
/// above.
///
/// # Example
///
/// ```rust,ignore
/// use crucible::prelude::*;
///
/// #[crucible::quickcheck]
/// fn minting_never_decreases_the_balance(amount: SorobanAmount) {
///     let amount = amount.get() % 1_000_000;
///     let env = MockEnv::builder().build();
///     let token = MockToken::xlm(&env);
///     let alice = AccountBuilder::new(&env).name("alice").build();
///
///     let before = token.balance(&alice.address());
///     token.mint(&alice.address(), amount);
///     assert!(token.balance(&alice.address()) >= before);
/// }
///
/// #[crucible::quickcheck(cases = 32, seed = 42)]
/// fn addition_is_commutative(a: i64, b: i64) {
///     assert_eq!(a.wrapping_add(b), b.wrapping_add(a));
/// }
/// ```
///
/// # Generated code
///
/// The body is moved into a closure with normalized tuple argument identifiers
/// (`arg_0, arg_1, ...`) that are destructured in the block preamble, so
/// parameter names, mutable bindings, and patterns work exactly as written:
///
/// ```rust,ignore
/// #[test]
/// fn addition_is_commutative() {
///     crucible::quickcheck::check::<(i64, i64), _>(
///         "addition_is_commutative",
///         crucible::quickcheck::Config { cases: 32, seed: Some(42), ..Default::default() },
///         |(arg_0, arg_1)| {
///             let a = arg_0;
///             let b = arg_1;
///             /* original body */
///         },
///     );
/// }
/// ```
#[proc_macro_attribute]
pub fn quickcheck(args: TokenStream, input: TokenStream) -> TokenStream {
    let config = match QuickcheckArgs::parse(args.into()) {
        Ok(config) => config,
        Err(err) => return err.to_compile_error().into(),
    };

    let func = parse_macro_input!(input as syn::ItemFn);
    match expand_quickcheck(config, func) {
        Ok(tokens) => tokens.into(),
        Err(err) => err.to_compile_error().into(),
    }
}

/// The `cases` / `shrink` / `seed` / `size` / `max_depth` arguments of `#[quickcheck]`.
#[derive(Default)]
struct QuickcheckArgs {
    cases: Option<syn::Expr>,
    shrink: Option<syn::Expr>,
    seed: Option<syn::Expr>,
    size: Option<syn::Expr>,
    max_depth: Option<syn::Expr>,
}

impl QuickcheckArgs {
    /// Parses a comma-separated list of `name = value` pairs.
    fn parse(tokens: proc_macro2::TokenStream) -> Result<Self, Error> {
        let mut parsed = Self::default();
        if tokens.is_empty() {
            return Ok(parsed);
        }

        let metas = syn::parse::Parser::parse2(
            syn::punctuated::Punctuated::<syn::MetaNameValue, syn::Token![,]>::parse_terminated,
            tokens,
        )?;

        for meta in metas {
            let slot = if meta.path.is_ident("cases") {
                &mut parsed.cases
            } else if meta.path.is_ident("shrink") {
                &mut parsed.shrink
            } else if meta.path.is_ident("seed") {
                &mut parsed.seed
            } else if meta.path.is_ident("size") {
                &mut parsed.size
            } else if meta.path.is_ident("max_depth") {
                &mut parsed.max_depth
            } else {
                return Err(Error::new_spanned(
                    &meta.path,
                    "unknown #[quickcheck] argument; expected one of `cases`, `shrink`, `seed`, `size`, `max_depth`",
                ));
            };

            if slot.is_some() {
                return Err(Error::new_spanned(
                    &meta.path,
                    "duplicate #[quickcheck] argument",
                ));
            }
            *slot = Some(meta.value);
        }

        Ok(parsed)
    }
}

/// Builds the `#[test]` function that drives the property.
fn expand_quickcheck(
    args: QuickcheckArgs,
    func: syn::ItemFn,
) -> Result<proc_macro2::TokenStream, Error> {
    // Bind every ItemFn field explicitly so syn 2.x/3.x AST additions (e.g.
    // `modifiers`) surface as compile errors here instead of being silently
    // dropped by `..`, which previously masked missing-attribute / return-type
    // diagnostics for #[crucible::quickcheck] / #[test] wrappers.
    let syn::ItemFn {
        attrs,
        vis,
        modifiers,
        sig,
        block,
    } = func;

    if let Some(defaultness) = &modifiers.defaultness {
        return Err(Error::new_spanned(
            defaultness,
            "#[quickcheck] does not support `default` function modifiers",
        ));
    }
    if let Some(asyncness) = &sig.asyncness {
        return Err(Error::new_spanned(
            asyncness,
            "#[quickcheck] does not support async functions",
        ));
    }
    if let Some(constness) = &sig.constness {
        return Err(Error::new_spanned(
            constness,
            "#[quickcheck] does not support const functions",
        ));
    }
    if let Some(abi) = &sig.abi {
        return Err(Error::new_spanned(
            abi,
            "#[quickcheck] does not support functions with an explicit ABI",
        ));
    }
    // Explicit return-signature validation: only bare `()` / omitted return is
    // allowed so Result/Option/typed returns fail at expansion time with a
    // clear diagnostic rather than expanding into a broken #[test].
    match &sig.output {
        syn::ReturnType::Default => {}
        syn::ReturnType::Type(_, ty) => {
            return Err(Error::new_spanned(
                ty,
                "#[quickcheck] properties must return `()`; assert inside the body instead",
            ));
        }
    }
    if sig.inputs.is_empty() {
        return Err(Error::new_spanned(
            &sig.ident,
            "#[quickcheck] requires at least one parameter to generate; \
             a function with no inputs is an ordinary #[test]",
        ));
    }

    // Split the parameter list into the patterns to destructure and the types
    // to generate. Function parameter patterns are normalized into fresh
    // `arg_0, arg_1, ...` identifiers in the closure header, and destructured
    // back into the original patterns via preamble `let #pat = #ident;` statements
    // at the beginning of the inner test block.
    let mut patterns = Vec::new();
    let mut types = Vec::new();
    for arg in &sig.inputs {
        match arg {
            syn::FnArg::Typed(pat_type) => {
                patterns.push(pat_type.pat.clone());
                types.push(pat_type.ty.clone());
            }
            syn::FnArg::Receiver(receiver) => {
                return Err(Error::new_spanned(
                    receiver,
                    "#[quickcheck] cannot be applied to methods taking `self`",
                ));
            }
        }
    }

    let arg_idents: Vec<syn::Ident> = (0..patterns.len())
        .map(|i| syn::Ident::new(&format!("arg_{i}"), proc_macro2::Span::call_site()))
        .collect();
    let stmts = &block.stmts;

    let name = &sig.ident;
    let name_literal = name.to_string();
    let generics = &sig.generics;
    let where_clause = &sig.generics.where_clause;

    let field = |value: &Option<syn::Expr>, name: &str| -> proc_macro2::TokenStream {
        let ident = syn::Ident::new(name, proc_macro2::Span::call_site());
        match value {
            Some(expr) => quote! { #ident: #expr, },
            None => quote! {},
        }
    };
    let cases = field(&args.cases, "cases");
    let shrink = field(&args.shrink, "shrink_iters");
    let size = field(&args.size, "size");
    let max_depth = field(&args.max_depth, "max_depth");
    // `seed` is an `Option<u64>` in the config, so the literal has to be wrapped.
    let seed = match &args.seed {
        Some(expr) => quote! { seed: ::core::option::Option::Some(#expr), },
        None => quote! {},
    };

    // Preserve outer attributes from the source AST — especially `///` doc
    // comments (`#[doc = ...]`) — so IDE hover tooltips and
    // `cargo test -- --nocapture` summaries keep the author's documentation.
    let doc_attrs = attrs.iter().filter(|attr| attr.path().is_ident("doc"));
    let other_attrs = attrs.iter().filter(|attr| !attr.path().is_ident("doc"));

    Ok(quote! {
        #(#doc_attrs)*
        #(#other_attrs)*
        #[test]
        #vis fn #name #generics () #where_clause {
            ::crucible::quickcheck::check::<( #(#types,)* ), _>(
                #name_literal,
                ::crucible::quickcheck::Config {
                    #cases
                    #shrink
                    #seed
                    #size
                    #max_depth
                    ..::core::default::Default::default()
                },
                |( #(#arg_idents,)* )| {
                    #( let #patterns = #arg_idents; )*
                    #(#stmts)*
                },
            );
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fixture_derive_hygienic_contract_client_expansion() {
        let input: syn::DeriveInput = syn::parse_quote! {
            struct MyFixture {
                env: MockEnv,
                #[contract_client(contract = MyContract)]
                client: MyClient,
                count: u32,
            }
        };

        let generated = expand_fixture_derive(input).unwrap().to_string();

        // Must qualify MockEnv as ::crucible::MockEnv
        assert!(
            generated.contains(":: crucible :: MockEnv :: builder ()"),
            "Expected ::crucible::MockEnv::builder(), got: {}",
            generated
        );

        // Must register contract
        assert!(
            generated.contains(". with_contract :: < MyContract > ()"),
            "Expected .with_contract::<MyContract>(), got: {}",
            generated
        );

        // Must bind client using hygienic __crucible_env.inner() and contract_id
        assert!(
            generated.contains("< MyClient > :: new (__crucible_env . inner () , & __crucible_env . contract_id :: < MyContract > ())"),
            "Expected hygienic client initialization, got: {}",
            generated
        );

        // Must initialize non-client field with ::core::default::Default::default()
        assert!(
            generated.contains(":: core :: default :: Default :: default ()"),
            "Expected ::core::default::Default::default(), got: {}",
            generated
        );

        // Must initialize struct with env: __crucible_env
        assert!(
            generated.contains("env : __crucible_env"),
            "Expected env: __crucible_env, got: {}",
            generated
        );
    }

    /// `syn::Error`'s `Display` only renders the first message, so assertions
    /// about combined diagnostic notes must inspect the compiler rendering.
    fn diagnostics(err: &Error) -> String {
        err.to_compile_error().to_string()
    }

    #[test]
    fn malformed_derive_attribute_is_reported() {
        let attr: syn::Attribute = syn::parse_quote!(#[derive(Fixture + Debug)]);
        assert!(has_derive(&[attr], "Debug").is_err());

        let empty: syn::Attribute = syn::parse_quote!(#[derive()]);
        assert!(has_derive(&[empty], "Debug").is_err());
    }

    #[test]
    fn test_parse_fixture_args_empty() {
        let args = quote! {};
        let result = parse_fixture_args(args).expect("empty args should succeed");
        assert!(result.is_empty());
    }

    #[test]
    fn test_parse_fixture_args_valid() {
        let args = quote! { requires = [TokenFixture, OracleFixture] };
        let result = parse_fixture_args(args).expect("valid args should succeed");
        assert_eq!(result.len(), 2);
        assert_eq!(result[0].segments.last().unwrap().ident, "TokenFixture");
        assert_eq!(result[1].segments.last().unwrap().ident, "OracleFixture");
    }

    #[test]
    fn test_parse_fixture_args_syntax_error_preserves_cause() {
        // Consecutive commas in array is a syn syntax error
        let args = quote! { requires = [TokenFixture,,] };
        let err = parse_fixture_args(args).expect_err("syntax error must fail");
        let err_msg = diagnostics(&err);
        // Preserves underlying syn error cause
        assert!(
            err_msg.contains("expected") || err_msg.contains("unexpected"),
            "Expected underlying syn error, got: {err_msg}"
        );
        // And chains the diagnostic note indicating expected format
        assert!(
            err_msg.contains("#[fixture] takes no arguments other than `requires = [..]`"),
            "Expected combined diagnostic note, got: {err_msg}"
        );
    }

    #[test]
    fn test_parse_fixture_args_non_array_value() {
        let args = quote! { requires = "TokenFixture" };
        let err = parse_fixture_args(args).expect_err("string literal should fail");
        let err_msg = diagnostics(&err);
        assert!(err_msg.contains("`requires` expects a list of fixture types"));
        assert!(err_msg.contains("note: expected an array of fixture type names"));
    }

    #[test]
    fn test_parse_fixture_args_invalid_element_type() {
        let args = quote! { requires = [123, "invalid"] };
        let err = parse_fixture_args(args).expect_err("non-path elements must fail");
        let err_msg = diagnostics(&err);
        assert!(err_msg.contains("each entry in `requires` must be a fixture type name"));
        assert!(err_msg.contains("note: expected a type path"));
    }

    #[test]
    fn test_parse_fixture_args_unrecognized_argument() {
        let args = quote! { invalid_arg = [TokenFixture] };
        let err = parse_fixture_args(args).expect_err("unknown argument must fail");
        let err_msg = diagnostics(&err);
        assert!(err_msg.contains("#[fixture] takes no arguments other than `requires = [..]`"));
        assert!(err_msg.contains("note: expected syntax is `#[fixture(requires = [..])]`"));
    }

    #[test]
    fn test_quickcheck_normalizes_patterns_and_emits_preamble() {
        let input: syn::ItemFn = syn::parse_quote! {
            fn test_patterns(mut x: u32, ref y: u32, (a, b): (u16, u16)) {
                x += 1;
                let _ = *y;
                let _ = a + b;
            }
        };

        let generated = expand_quickcheck(QuickcheckArgs::default(), input)
            .expect("expansion should succeed")
            .to_string();

        // Closure header must use normalized fresh identifiers `arg_0, arg_1, arg_2`
        assert!(
            generated.contains("| (arg_0 , arg_1 , arg_2 ,) |"),
            "Expected normalized closure args `| (arg_0 , arg_1 , arg_2 ,) |`, got: {generated}"
        );

        // Inner test block must start with preamble destructuring statements
        assert!(
            generated.contains("let mut x = arg_0 ;"),
            "Expected preamble `let mut x = arg_0 ;`, got: {generated}"
        );
        assert!(
            generated.contains("let ref y = arg_1 ;"),
            "Expected preamble `let ref y = arg_1 ;`, got: {generated}"
        );
        assert!(
            generated.contains("let (a , b) = arg_2 ;"),
            "Expected preamble `let (a , b) = arg_2 ;`, got: {generated}"
        );
    }

    #[test]
    fn test_quickcheck_single_mut_parameter() {
        let input: syn::ItemFn = syn::parse_quote! {
            fn prop_single_mut(mut count: u32) {
                count += 1;
            }
        };

        let generated = expand_quickcheck(QuickcheckArgs::default(), input)
            .expect("expansion should succeed")
            .to_string();

        assert!(
            generated.contains("| (arg_0 ,) |"),
            "Expected closure header `| (arg_0 ,) |`, got: {generated}"
        );
        assert!(
            generated.contains("let mut count = arg_0 ;"),
            "Expected preamble `let mut count = arg_0 ;`, got: {generated}"
        );
    }

    #[test]
    fn test_quickcheck_struct_pattern_destructuring() {
        let input: syn::ItemFn = syn::parse_quote! {
            fn prop_struct(Point { x, y }: Point) {
                assert_eq!(x, y);
            }
        };

        let generated = expand_quickcheck(QuickcheckArgs::default(), input)
            .expect("expansion should succeed")
            .to_string();

        assert!(
            generated.contains("| (arg_0 ,) |"),
            "Expected closure header `| (arg_0 ,) |`, got: {generated}"
        );
        assert!(
            generated.contains("let Point { x , y } = arg_0 ;"),
            "Expected preamble `let Point {{ x , y }} = arg_0 ;`, got: {generated}"
        );
    }
}
