//! Assertion macros for Soroban contract testing.
//!
//! These macros provide ergonomic assertions for common test patterns:
//! - `assert_reverts!` — assert a contract call panics (reverts)
//! - `assert_emitted!` — assert a specific event was emitted
//! - `assert_emitted_with_topics!` — assert an event with an exact topic sequence was emitted
//! - `assert_not_emitted!` — assert no events were emitted
//! - `assert_approx_eq!` — assert two numeric values are within a tolerance

/// Asserts that a contract invocation panics (reverts).
///
/// In Soroban's test environment, contract errors manifest as panics.
/// This macro wraps the expression in [`std::panic::catch_unwind`] and
/// asserts the panic occurred.
///
/// # Example
///
/// ```ignore
/// assert_reverts!(client.transfer(&alice, &bob, &(-1_i128)));
/// assert_reverts!(client.claim(), "too early");
/// ```
///
/// Pass `err = <variant>` to require a specific `#[contracterror]` variant.
/// Prefixing the environment demangles the actual error through the variants
/// registered with [`MockEnv::register_errors`](crate::env::MockEnv::register_errors):
///
/// ```ignore
/// assert_reverts!(client.admin_only(), err = VaultError::Unauthorized);
/// assert_reverts!(env, client.admin_only(), err = VaultError::Unauthorized);
/// ```
#[macro_export]
macro_rules! assert_reverts {
    ($expr:expr, err = $err:expr $(,)?) => {{
        extern crate std;
        let __result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            $expr;
        }));
        $crate::assertions::assert_reverted_with_error(__result, $err, stringify!($expr), None);
    }};
    ($env:expr, $expr:expr, err = $err:expr $(,)?) => {{
        extern crate std;
        let __result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            $expr;
        }));
        $crate::assertions::assert_reverted_with_error(
            __result,
            $err,
            stringify!($expr),
            Some(&*$env.error_registry()),
        );
    }};
    ($expr:expr) => {{
        extern crate std;
        let __result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            $expr;
        }));
        assert!(
            __result.is_err(),
            "assert_reverts! failed: the expression did not revert (panic).\n\
             \n\
             Expression: {expr}",
            expr = stringify!($expr),
        );
    }};
    ($expr:expr, $msg:literal) => {{
        extern crate std;
        let __result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            $expr;
        }));
        assert!(
            __result.is_err(),
            "assert_reverts! failed: the expression did not revert (panic).\n\
             \n\
             Expression : {expr}\n\
             Context    : {ctx}",
            expr = stringify!($expr),
            ctx = $msg,
        );
    }};
}

/// Asserts that a specific event was emitted (among any others).
///
/// Searches the event log for at least one entry matching the given contract
/// address, topics tuple, and data value. Other events may also be present.
/// Topics are passed as a tuple and converted to `Vec<Val>` via
/// [`soroban_sdk::IntoVal`].
///
/// # Example
///
/// ```ignore
/// client.increment();
/// assert_emitted!(
///     env,
///     contract_id,
///     (symbol_short!("incr"),),
///     1_u32
/// );
/// ```
#[macro_export]
macro_rules! assert_emitted {
    // Key-value: contract, topics, data
    ($env:expr, contract: $contract:expr, topics: $topics:expr, data: $data:expr) => {{
        use $crate::assertions::AsEnv as _;
        use soroban_sdk::IntoVal as _;
        let __env = $env.as_env();
        let __want_contract: soroban_sdk::Address = ($contract).clone();
        let __want_topics: soroban_sdk::Vec<soroban_sdk::Val> = ($topics).into_val(__env);
        let __want_data: soroban_sdk::Val = ($data).into_val(__env);
        $crate::assertions::assert_emitted_event(
            __env,
            Some(&__want_contract),
            __want_topics,
            Some(__want_data),
            None,
            None,
        );
    }};

    // Key-value: topics, data
    ($env:expr, topics: $topics:expr, data: $data:expr) => {{
        use $crate::assertions::AsEnv as _;
        use soroban_sdk::IntoVal as _;
        let __env = $env.as_env();
        let __want_topics: soroban_sdk::Vec<soroban_sdk::Val> = ($topics).into_val(__env);
        let __want_data: soroban_sdk::Val = ($data).into_val(__env);
        $crate::assertions::assert_emitted_event(
            __env,
            None,
            __want_topics,
            Some(__want_data),
            None,
            None,
        );
    }};

    // Key-value: contract, topics
    ($env:expr, contract: $contract:expr, topics: $topics:expr) => {{
        use $crate::assertions::AsEnv as _;
        use soroban_sdk::IntoVal as _;
        let __env = $env.as_env();
        let __want_contract: soroban_sdk::Address = ($contract).clone();
        let __want_topics: soroban_sdk::Vec<soroban_sdk::Val> = ($topics).into_val(__env);
        $crate::assertions::assert_emitted_event(
            __env,
            Some(&__want_contract),
            __want_topics,
            None,
            None,
            None,
        );
    }};

    // Key-value: topics, count
    ($env:expr, topics: $topics:expr, count: $count:expr) => {{
        use $crate::assertions::AsEnv as _;
        use soroban_sdk::IntoVal as _;
        let __env = $env.as_env();
        let __want_topics: soroban_sdk::Vec<soroban_sdk::Val> = ($topics).into_val(__env);
        $crate::assertions::assert_emitted_event(
            __env,
            None,
            __want_topics,
            None,
            Some($count),
            None,
        );
    }};

    // Key-value: contract, topics, count
    ($env:expr, contract: $contract:expr, topics: $topics:expr, count: $count:expr) => {{
        use $crate::assertions::AsEnv as _;
        use soroban_sdk::IntoVal as _;
        let __env = $env.as_env();
        let __want_contract: soroban_sdk::Address = ($contract).clone();
        let __want_topics: soroban_sdk::Vec<soroban_sdk::Val> = ($topics).into_val(__env);
        $crate::assertions::assert_emitted_event(
            __env,
            Some(&__want_contract),
            __want_topics,
            None,
            Some($count),
            None,
        );
    }};

    // Key-value: topics, at_index, data
    ($env:expr, topics: $topics:expr, at_index: $at_index:expr, data: $data:expr) => {{
        use $crate::assertions::AsEnv as _;
        use soroban_sdk::IntoVal as _;
        let __env = $env.as_env();
        let __want_topics: soroban_sdk::Vec<soroban_sdk::Val> = ($topics).into_val(__env);
        let __want_data: soroban_sdk::Val = ($data).into_val(__env);
        $crate::assertions::assert_emitted_event(
            __env,
            None,
            __want_topics,
            Some(__want_data),
            None,
            Some($at_index),
        );
    }};

    // Key-value: contract, topics, at_index, data
    ($env:expr, contract: $contract:expr, topics: $topics:expr, at_index: $at_index:expr, data: $data:expr) => {{
        use $crate::assertions::AsEnv as _;
        use soroban_sdk::IntoVal as _;
        let __env = $env.as_env();
        let __want_contract: soroban_sdk::Address = ($contract).clone();
        let __want_topics: soroban_sdk::Vec<soroban_sdk::Val> = ($topics).into_val(__env);
        let __want_data: soroban_sdk::Val = ($data).into_val(__env);
        $crate::assertions::assert_emitted_event(
            __env,
            Some(&__want_contract),
            __want_topics,
            Some(__want_data),
            None,
            Some($at_index),
        );
    }};

    // Key-value: topics
    ($env:expr, topics: $topics:expr) => {{
        use $crate::assertions::AsEnv as _;
        use soroban_sdk::IntoVal as _;
        let __env = $env.as_env();
        let __want_topics: soroban_sdk::Vec<soroban_sdk::Val> = ($topics).into_val(__env);
        $crate::assertions::assert_emitted_event(
            __env,
            None,
            __want_topics,
            None,
            None,
            None,
        );
    }};

    // Positional 4-argument form: env, contract_id, topics, data
    ($env:expr, $contract_id:expr, $topics:expr, $data:expr) => {{
        use $crate::assertions::AsEnv as _;
        use soroban_sdk::IntoVal as _;
        let __env = $env.as_env();
        let __want_contract: soroban_sdk::Address = ($contract_id).clone();
        let __want_topics: soroban_sdk::Vec<soroban_sdk::Val> = ($topics).into_val(__env);
        let __want_data: soroban_sdk::Val = ($data).into_val(__env);
        $crate::assertions::assert_emitted_event(
            __env,
            Some(&__want_contract),
            __want_topics,
            Some(__want_data),
            None,
            None,
        );
    }};

    // Positional 3-argument form: env, topics, data
    ($env:expr, $topics:expr, $data:expr) => {{
        use $crate::assertions::AsEnv as _;
        use soroban_sdk::IntoVal as _;
        let __env = $env.as_env();
        let __want_topics: soroban_sdk::Vec<soroban_sdk::Val> = ($topics).into_val(__env);
        let __want_data: soroban_sdk::Val = ($data).into_val(__env);
        $crate::assertions::assert_emitted_event(
            __env,
            None,
            __want_topics,
            Some(__want_data),
            None,
            None,
        );
    }};
}

/// Asserts that an event was emitted with an exact topic sequence.
///
/// Unlike [`assert_emitted!`], this macro requires every topic to match and
/// requires the event to have no additional topics. This is useful when an
/// event includes a topic hash that distinguishes it from other events.
///
/// # Example
///
/// ```ignore
/// assert_emitted_with_topics!(
///     env,
///     contract: contract_id,
///     topics: (symbol_short!("transfer"), topic_hash),
///     data: 100_i128
/// );
/// ```
#[macro_export]
macro_rules! assert_emitted_with_topics {
    (@assert $env:expr, $contract:expr, $topics:expr, $data:expr) => {{
        use $crate::assertions::AsEnv as _;
        use soroban_sdk::IntoVal as _;
        let __env = $env.as_env();
        let __want_contract: Option<soroban_sdk::Address> = $contract;
        let __want_topics: soroban_sdk::Vec<soroban_sdk::Val> = ($topics).into_val(__env);
        let __want_data: Option<soroban_sdk::Val> =
            ($data).map(|data| data.into_val(__env));
        $crate::assertions::assert_emitted_event_with_topics(
            __env,
            __want_contract.as_ref(),
            __want_topics,
            __want_data,
        );
    }};

    ($env:expr, contract: $contract:expr, topics: $topics:expr, data: $data:expr) => {
        $crate::assert_emitted_with_topics!(
            @assert $env,
            Some(($contract).clone()),
            $topics,
            Some($data)
        )
    };
    ($env:expr, topics: $topics:expr, data: $data:expr) => {
        $crate::assert_emitted_with_topics!(@assert $env, None, $topics, Some($data))
    };
    ($env:expr, contract: $contract:expr, topics: $topics:expr) => {
        $crate::assert_emitted_with_topics!(@assert $env, Some(($contract).clone()), $topics, None)
    };
    ($env:expr, topics: $topics:expr) => {
        $crate::assert_emitted_with_topics!(@assert $env, None, $topics, None)
    };
}

/// Asserts that an event matching the given topic pattern (with wildcard support via the `_` symbol)
/// and optional data payload was emitted by the contract.
///
/// Wildcard symbols (`symbol_short!("_")`, `symbol_short!("_")`) match any topic segment.
///
/// # Example
///
/// ```ignore
/// assert_event_matches!(
///     env,
///     contract_id,
///     (symbol_short!("transfer"), symbol_short!("_"), symbol_short!("_"))
/// );
///
/// assert_event_matches!(
///     env,
///     contract_id,
///     (symbol_short!("mint"), symbol_short!("_")),
///     1000_u128
/// );
/// ```
#[macro_export]
macro_rules! assert_event_matches {
    ($env:expr, $contract_id:expr, $topics:expr) => {{
        extern crate std;
        let __parsed = $env.events_parsed($topics);
        let __want_contract: soroban_sdk::Address = $contract_id.clone();
        let __matching = __parsed.iter().any(|ev| ev.contract == __want_contract);
        assert!(
            __matching,
            "assert_event_matches! failed: no matching event found for contract {:?} with topic pattern {:?}",
            __want_contract,
            $topics
        );
    }};
    ($env:expr, $contract_id:expr, $topics:expr, $data:expr) => {{
        extern crate std;
        use soroban_env_host::Compare as _;
        use soroban_sdk::IntoVal as _;
        let __env = $env.inner();
        let __want_data: soroban_sdk::Val = ($data).into_val(__env);
        let __parsed = $env.events_parsed($topics);
        let __want_contract: soroban_sdk::Address = $contract_id.clone();
        let __matching = __parsed.iter().any(|ev| {
            ev.contract == __want_contract
                && __env.compare(&ev.data, &__want_data) == Ok(core::cmp::Ordering::Equal)
        });
        assert!(
            __matching,
            "assert_event_matches! failed: no matching event found for contract {:?} with topic pattern {:?} and expected data payload {:?}",
            __want_contract,
            $topics,
            __want_data
        );
    }};
}

/// Asserts that no events were emitted.
///
/// # Example
///
/// ```ignore
/// client.get(); // read-only, no events
/// assert_not_emitted!(env);
/// ```
#[macro_export]
macro_rules! assert_not_emitted {
    ($env:expr) => {{
        use $crate::assertions::AsEnv as _;
        $crate::assertions::assert_not_emitted_event($env.as_env());
    }};
}

/// Asserts two numeric values are approximately equal within a tolerance.
///
/// This is useful for fee and reward calculations where rounding can produce
/// small expected deltas.
///
/// # Example
///
/// ```ignore
/// crate::assert_approx_eq!(100_i128, 101_i128, 1_i128);
/// crate::assert_approx_eq!(10.0_f64, 10.01_f64, 0.02_f64);
/// ```
///
/// NaN values and non-finite tolerances are rejected. Equal infinities are
/// considered equal; an infinity cannot be approximately equal to a different
/// value.
#[doc(hidden)]
pub trait ApproxEqValue: Copy + PartialOrd + core::fmt::Debug {
    fn is_nan(value: Self) -> bool;
    fn is_valid_tolerance(tolerance: Self) -> bool;
    fn checked_abs_diff(actual: Self, expected: Self) -> Option<Self>;
}

macro_rules! impl_signed_approx_eq {
    ($($ty:ty),+ $(,)?) => {
        $(
            impl ApproxEqValue for $ty {
                fn is_nan(_: Self) -> bool {
                    false
                }

                fn is_valid_tolerance(tolerance: Self) -> bool {
                    tolerance >= 0
                }

                fn checked_abs_diff(actual: Self, expected: Self) -> Option<Self> {
                    if actual >= expected {
                        actual.checked_sub(expected)
                    } else {
                        expected.checked_sub(actual)
                    }
                }
            }
        )+
    };
}

macro_rules! impl_unsigned_approx_eq {
    ($($ty:ty),+ $(,)?) => {
        $(
            impl ApproxEqValue for $ty {
                fn is_nan(_: Self) -> bool {
                    false
                }

                fn is_valid_tolerance(_: Self) -> bool {
                    true
                }

                fn checked_abs_diff(actual: Self, expected: Self) -> Option<Self> {
                    if actual >= expected {
                        actual.checked_sub(expected)
                    } else {
                        expected.checked_sub(actual)
                    }
                }
            }
        )+
    };
}

impl_signed_approx_eq!(i8, i16, i32, i64, i128, isize);
impl_unsigned_approx_eq!(u8, u16, u32, u64, u128, usize);

macro_rules! impl_float_approx_eq {
    ($($ty:ty),+ $(,)?) => {
        $(
            impl ApproxEqValue for $ty {
                fn is_nan(value: Self) -> bool {
                    value.is_nan()
                }

                fn is_valid_tolerance(tolerance: Self) -> bool {
                    tolerance.is_finite() && tolerance >= 0.0
                }

                fn checked_abs_diff(actual: Self, expected: Self) -> Option<Self> {
                    if actual == expected {
                        Some(0.0)
                    } else if actual.is_finite() && expected.is_finite() {
                        Some((actual - expected).abs())
                    } else {
                        None
                    }
                }
            }
        )+
    };
}

impl_float_approx_eq!(f32, f64);

#[doc(hidden)]
pub fn assert_approx_eq_impl<T: ApproxEqValue>(
    actual: T,
    expected: T,
    tolerance: T,
    message: Option<&str>,
) {
    let message = message.unwrap_or("assert_approx_eq! failed");
    assert!(
        !T::is_nan(actual) && !T::is_nan(expected) && !T::is_nan(tolerance),
        "{}: NaN is not a valid input.\n\
         \n\
         actual    = {:?}\n\
         expected  = {:?}\n\
         tolerance = {:?}",
        message,
        actual,
        expected,
        tolerance,
    );
    assert!(
        T::is_valid_tolerance(tolerance),
        "{}: tolerance must be non-negative and finite.\n\
         \n\
         actual    = {:?}\n\
         expected  = {:?}\n\
         tolerance = {:?}",
        message,
        actual,
        expected,
        tolerance,
    );

    let difference = T::checked_abs_diff(actual, expected);
    assert!(
        matches!(difference, Some(value) if value <= tolerance),
        "{}: difference {:?} exceeds tolerance {:?}.\n\
         \n\
         actual   = {:?}\n\
         expected = {:?}",
        message,
        difference,
        tolerance,
        actual,
        expected,
    );
}

#[macro_export]
macro_rules! assert_approx_eq {
    ($actual:expr, $expected:expr, $tolerance:expr, $msg:literal) => {{
        let __actual = $actual;
        let __expected = $expected;
        let __tolerance = $tolerance;
        $crate::macros::assert_approx_eq_impl(__actual, __expected, __tolerance, Some($msg));
    }};
    ($actual:expr, $expected:expr, $tolerance:expr) => {{
        let __actual = $actual;
        let __expected = $expected;
        let __tolerance = $tolerance;
        $crate::macros::assert_approx_eq_impl(__actual, __expected, __tolerance, None);
    }};
}

/// Asserts that a storage entry does not exceed a configured byte threshold.
///
/// This is a best-effort heuristic: it estimates the serialized size of the
/// value using Soroban's XDR wire-format approximations.  The exact size can
/// vary slightly depending on the host implementation, but this provides a
/// useful guard against deploying entries that exceed the 64KB Soroban ledger
/// entry limit.
///
/// A warning is emitted (via `eprintln!`) when the entry exceeds 80% of the
/// maximum capacity.
///
/// # Arguments
///
/// * `$value` - The value to assert the size of
/// * `$max_bytes` - Maximum allowed size in bytes (defaults to 65536 = 64KB)
///
/// # Example
///
/// ```ignore
/// use crucible::prelude::*;
///
/// let data: Vec<u32> = vec![1, 2, 3];
/// assert_storage_entry_size_limit!(data, 1024);
/// ```
#[macro_export]
macro_rules! assert_storage_entry_size_limit {
    ($value:expr) => {{
        const DEFAULT_MAX: usize = 65536;
        $crate::assert_storage_entry_size_limit!($value, DEFAULT_MAX);
    }};
    ($value:expr, $max_bytes:expr) => {{
        extern crate std;
        let __size = $crate::storage_size::estimate_size(&$value);
        let __max: usize = $max_bytes;
        let __warn_threshold = (__max as f64 * 0.8) as usize;

        if __size > __warn_threshold {
            eprintln!(
                "warning: storage entry size {} bytes exceeds 80% of {} byte limit",
                __size, __max
            );
        }

        assert!(
            __size <= __max,
            "assert_storage_entry_size_limit! failed: estimated size {} bytes exceeds {} byte limit.\n\
             \n\
             Value type : {ty}\n\
             Value      : {value:?}",
            __size,
            __max,
            ty = std::any::type_name_of_val(&$value),
            value = $value,
        );
    }};
}

/// Asserts that the recorded authorization tree matches a declared one exactly.
///
/// Soroban Protocol 21+ authorizes an invocation as a tree: a signature on a
/// root call covers a specific set of sub-invocations. This macro checks the
/// whole delegation graph — signer, contract, function, `require_auth_for_args`
/// arguments, and nesting — rather than merely that some address signed
/// something, which is what lets an under-authorized sub-invocation slip
/// through a test and fail in production.
///
/// On failure it reports each divergence (missing, unexpected, or misplaced)
/// with its path into the tree, followed by the tree the host actually
/// recorded.
///
/// # Syntax
///
/// ```ignore
/// assert_auth_tree!(env, [
///     signer => contract.function(arg, ...),
///     signer => contract.function(arg, ...) => [
///         sub_contract.sub_function(arg, ...),
///         sub_contract.other(arg, ...) => [ /* deeper still */ ],
///     ],
/// ]);
/// ```
///
/// `signer` and `contract` are [`Address`](soroban_sdk::Address) expressions,
/// `function` is a bare identifier naming the invoked function, and the
/// arguments are the values the authorization covers.
///
/// # Example
///
/// ```ignore
/// use crucible::prelude::*;
///
/// // `alice` signs the escrow release, which in turn moves tokens.
/// escrow.release(&alice, &amount);
/// assert_auth_tree!(env, [
///     alice => escrow_id.release(alice.clone(), amount) => [
///         token_id.transfer(escrow_id.clone(), bob.clone(), amount),
///     ],
/// ]);
/// ```
///
/// # Panics
///
/// Panics with a full diagnostic when the recorded tree differs in any way.
#[macro_export]
macro_rules! assert_auth_tree {
    ($env:expr, [ $($tt:tt)* ]) => {{
        extern crate std;
        let __env = $crate::assert_auth_tree!(@env $env);
        let __expected: std::vec::Vec<$crate::auth_tree::ExpectedAuth> =
            $crate::assert_auth_tree!(@entries __env, [] $($tt)*);
        $crate::auth_tree::verify_auth_tree(__env, &__expected).assert_matches();
    }};

    // Accepts either a `MockEnv` or a bare `soroban_sdk::Env`.
    (@env $env:expr) => {
        $crate::auth_tree::AsAuthEnv::as_auth_env(&$env)
    };

    // ── Entry list ──────────────────────────────────────────────────────────
    // Each entry is `signer => contract.function(args)` with optional
    // `=> [ sub-invocations ]`, accumulated into `$acc`.

    (@entries $env:expr, [$($acc:expr),*]) => {
        std::vec![$($acc),*]
    };
    (@entries $env:expr, [$($acc:expr),*] $signer:expr => $contract:ident . $function:ident ( $($args:expr),* $(,)? ) => [ $($subs:tt)* ] $(, $($rest:tt)*)?) => {
        $crate::assert_auth_tree!(@entries $env, [
            $($acc,)*
            $crate::auth_tree::ExpectedAuth {
                address: ::core::clone::Clone::clone(&$signer),
                invocation: $crate::assert_auth_tree!(
                    @node $env, $contract . $function ( $($args),* ) => [ $($subs)* ]
                ),
            }
        ] $($($rest)*)?)
    };
    (@entries $env:expr, [$($acc:expr),*] $signer:expr => $contract:ident . $function:ident ( $($args:expr),* $(,)? ) $(, $($rest:tt)*)?) => {
        $crate::assert_auth_tree!(@entries $env, [
            $($acc,)*
            $crate::auth_tree::ExpectedAuth {
                address: ::core::clone::Clone::clone(&$signer),
                invocation: $crate::assert_auth_tree!(
                    @node $env, $contract . $function ( $($args),* )
                ),
            }
        ] $($($rest)*)?)
    };

    // ── Sub-invocation list ─────────────────────────────────────────────────

    (@nodes $env:expr, [$($acc:expr),*]) => {
        std::vec![$($acc),*]
    };
    (@nodes $env:expr, [$($acc:expr),*] $contract:ident . $function:ident ( $($args:expr),* $(,)? ) => [ $($subs:tt)* ] $(, $($rest:tt)*)?) => {
        $crate::assert_auth_tree!(@nodes $env, [
            $($acc,)*
            $crate::assert_auth_tree!(
                @node $env, $contract . $function ( $($args),* ) => [ $($subs)* ]
            )
        ] $($($rest)*)?)
    };
    (@nodes $env:expr, [$($acc:expr),*] $contract:ident . $function:ident ( $($args:expr),* $(,)? ) $(, $($rest:tt)*)?) => {
        $crate::assert_auth_tree!(@nodes $env, [
            $($acc,)*
            $crate::assert_auth_tree!(@node $env, $contract . $function ( $($args),* ))
        ] $($($rest)*)?)
    };

    // ── Single node ─────────────────────────────────────────────────────────

    (@node $env:expr, $contract:ident . $function:ident ( $($args:expr),* $(,)? ) => [ $($subs:tt)* ]) => {
        $crate::auth_tree::ExpectedInvocation::new(
            ::core::clone::Clone::clone(&$contract),
            soroban_sdk::Symbol::new($env, stringify!($function)),
            $crate::assert_auth_tree!(@args $env, $($args),*),
        )
        .with_sub_invocations($crate::assert_auth_tree!(@nodes $env, [] $($subs)*))
    };
    (@node $env:expr, $contract:ident . $function:ident ( $($args:expr),* $(,)? )) => {
        $crate::auth_tree::ExpectedInvocation::new(
            ::core::clone::Clone::clone(&$contract),
            soroban_sdk::Symbol::new($env, stringify!($function)),
            $crate::assert_auth_tree!(@args $env, $($args),*),
        )
    };

    // Arguments are converted individually so each may have its own type.
    (@args $env:expr, $($args:expr),* $(,)?) => {{
        #[allow(unused_mut)]
        let mut __args = soroban_sdk::Vec::<soroban_sdk::Val>::new($env);
        $(
            __args.push_back(soroban_sdk::IntoVal::<
                soroban_sdk::Env,
                soroban_sdk::Val,
            >::into_val(&$args, $env));
        )*
        __args
    }};
}

#[cfg(test)]
mod tests {
    use crate::env::MockEnv;
    use soroban_sdk::{contract, contractimpl, symbol_short, BytesN, Env};

    // A minimal contract that publishes two events in one call.
    #[contract]
    #[derive(Default)]
    struct MultiEventContract;

    #[contractimpl]
    impl MultiEventContract {
        pub fn fire_two(env: Env) {
            env.events().publish((symbol_short!("first"),), 1_u32);
            env.events().publish((symbol_short!("second"),), 2_u32);
        }

        pub fn emit_hashed_topic(env: Env, topic_hash: BytesN<32>) {
            env.events()
                .publish((symbol_short!("transfer"), topic_hash), 100_i128);
        }
    }

    #[test]
    fn test_assert_emitted_finds_event_among_others() {
        let env = MockEnv::builder()
            .with_contract::<MultiEventContract>()
            .build();
        let id = env.contract_id::<MultiEventContract>();
        let client = MultiEventContractClient::new(env.inner(), &id);

        client.fire_two();

        // Each event should be found even though two events are present.
        crate::assert_emitted!(env, id, (symbol_short!("first"),), 1_u32);
        crate::assert_emitted!(env, id, (symbol_short!("second"),), 2_u32);
    }

    #[test]
    fn test_assert_emitted_with_topics_matches_topic_hash_and_data() {
        let env = MockEnv::builder()
            .with_contract::<MultiEventContract>()
            .build();
        let id = env.contract_id::<MultiEventContract>();
        let client = MultiEventContractClient::new(env.inner(), &id);
        let topic_hash = BytesN::from_array(env.inner(), &[7; 32]);

        client.emit_hashed_topic(&topic_hash);

        crate::assert_emitted_with_topics!(
            env,
            contract: id,
            topics: (symbol_short!("transfer"), topic_hash),
            data: 100_i128
        );
    }

    #[test]
    #[should_panic(expected = "no event matched the exact topics")]
    fn test_assert_emitted_with_topics_rejects_prefix_only_match() {
        let env = MockEnv::builder()
            .with_contract::<MultiEventContract>()
            .build();
        let id = env.contract_id::<MultiEventContract>();
        let client = MultiEventContractClient::new(env.inner(), &id);
        let topic_hash = BytesN::from_array(env.inner(), &[7; 32]);

        client.emit_hashed_topic(&topic_hash);

        crate::assert_emitted_with_topics!(
            env,
            contract: id,
            topics: (symbol_short!("transfer"),)
        );
    }

    #[test]
    #[should_panic(expected = "no event matched the exact topics")]
    fn test_assert_emitted_with_topics_rejects_different_topic_hash() {
        let env = MockEnv::builder()
            .with_contract::<MultiEventContract>()
            .build();
        let id = env.contract_id::<MultiEventContract>();
        let client = MultiEventContractClient::new(env.inner(), &id);
        let emitted_hash = BytesN::from_array(env.inner(), &[7; 32]);
        let other_hash = BytesN::from_array(env.inner(), &[8; 32]);

        client.emit_hashed_topic(&emitted_hash);

        crate::assert_emitted_with_topics!(
            env,
            contract: id,
            topics: (symbol_short!("transfer"), other_hash)
        );
    }

    #[test]
    fn test_assert_approx_eq_accepts_values_within_tolerance() {
        crate::assert_approx_eq!(100_i128, 102_i128, 2_i128);
        crate::assert_approx_eq!(10.0_f64, 10.01_f64, 0.02_f64);
    }

    #[test]
    #[should_panic(expected = "assert_approx_eq! failed")]
    fn test_assert_approx_eq_fails_outside_tolerance() {
        crate::assert_approx_eq!(1_000_000_i128, 1_000_010_i128, 5_i128);
    }

    #[test]
    #[should_panic(expected = "fee split rounding")]
    fn test_assert_approx_eq_includes_custom_message() {
        crate::assert_approx_eq!(100_i128, 200_i128, 1_i128, "fee split rounding");
    }

    #[test]
    fn test_assert_approx_eq_handles_signed_integer_boundaries() {
        crate::assert_approx_eq!(i64::MIN, i64::MIN, 0_i64);
        crate::assert_approx_eq!(i64::MIN + 1, i64::MIN, 1_i64);
        crate::assert_approx_eq!(i64::MAX, i64::MAX - 1, 1_i64);
    }

    #[test]
    #[should_panic(expected = "difference None exceeds tolerance")]
    fn test_assert_approx_eq_rejects_difference_beyond_integer_range() {
        crate::assert_approx_eq!(i64::MIN, i64::MAX, i64::MAX);
    }

    #[test]
    #[should_panic(expected = "NaN is not a valid input")]
    fn test_assert_approx_eq_rejects_nan_actual() {
        crate::assert_approx_eq!(f64::NAN, 1.0_f64, 0.0_f64);
    }

    #[test]
    #[should_panic(expected = "NaN is not a valid input")]
    fn test_assert_approx_eq_rejects_nan_expected() {
        crate::assert_approx_eq!(1.0_f64, f64::NAN, 0.0_f64);
    }

    #[test]
    #[should_panic(expected = "NaN is not a valid input")]
    fn test_assert_approx_eq_rejects_nan_tolerance() {
        crate::assert_approx_eq!(1.0_f64, 1.0_f64, f64::NAN);
    }

    #[test]
    fn test_assert_approx_eq_accepts_equal_infinities() {
        crate::assert_approx_eq!(f64::INFINITY, f64::INFINITY, 0.0_f64);
        crate::assert_approx_eq!(f64::NEG_INFINITY, f64::NEG_INFINITY, 0.0_f64);
    }

    #[test]
    #[should_panic(expected = "difference None exceeds tolerance")]
    fn test_assert_approx_eq_rejects_unequal_infinities() {
        crate::assert_approx_eq!(f64::INFINITY, f64::NEG_INFINITY, f64::MAX);
    }

    #[test]
    #[should_panic(expected = "difference None exceeds tolerance")]
    fn test_assert_approx_eq_rejects_infinity_against_finite_value() {
        crate::assert_approx_eq!(f64::INFINITY, f64::MAX, f64::MAX);
    }

    #[test]
    #[should_panic(expected = "tolerance must be non-negative and finite")]
    fn test_assert_approx_eq_rejects_infinite_tolerance() {
        crate::assert_approx_eq!(1.0_f64, 1.0_f64, f64::INFINITY);
    }
}
