//! Makes everything that needs to know all features from one list.

/// One line for each feature: what the screens call it, and its type.
///
/// It makes the types [`Open`], [`Input`] and [`Page`], which cross to the screens with one variant for each feature, and [`all`]. A
/// line can have a `#[cfg(..)]`.
macro_rules! features {
    ($( $(#[$only:meta])* $name:ident: $feature:ty; )*) => {
        /// Opens the page of a feature.
        #[derive(Clone, Debug)]
        pub enum Open {
            $( $(#[$only])* #[doc = concat!("For `", stringify!($feature), "`.")]
            $name(<$feature as Feature>::Open), )*
        }

        /// What the person does on such a page.
        #[derive(Clone, Debug)]
        pub enum Input {
            $( $(#[$only])* #[doc = concat!("For `", stringify!($feature), "`.")]
            $name(<$feature as Feature>::Input), )*
        }

        /// Such a page, always whole.
        #[derive(Clone, Debug)]
        pub enum Page {
            $( $(#[$only])* #[doc = concat!("Of `", stringify!($feature), "`.")]
            $name(<$feature as Feature>::Page), )*
        }

        /// The names of all features.
        pub const NAMES: &[&str] = &[$( $(#[$only])* <$feature as Feature>::NAME, )*];

        impl Open {
            /// As the core takes it: the name of the feature, and what only that feature opens.
            pub fn addressed(self) -> (&'static str, Parcel) {
                match self {
                    $( $(#[$only])* Self::$name(what) => (<$feature as Feature>::NAME, Parcel::new(what)), )*
                }
            }

            /// What the core gives when the feature with this name wants its page opened. The screens open it with a command of their own,
            /// as if the person had. `None` when there's no such feature.
            pub fn of(feature: &str, what: Parcel) -> Option<Self> {
                $( $(#[$only])* if feature == <$feature as Feature>::NAME {
                    return what.open().map(Self::$name);
                } )*
                None
            }
        }

        impl Input {
            /// As the core takes it. The number of the page says for whom it is.
            pub fn parcel(self) -> Parcel {
                match self {
                    $( $(#[$only])* Self::$name(what) => Parcel::new(what), )*
                }
            }

            /// What is in it. Nothing in it says for which feature it is, so if two have the same type for their inputs, it's the first
            /// of them. Only for tests.
            #[doc(hidden)]
            #[allow(unused_variables, reason = "without a feature, nobody looks at it")]
            pub fn in_parcel(input: &Parcel) -> Option<Self> {
                $( $(#[$only])* if let Some(what) = input.clone().open() {
                    return Some(Self::$name(what));
                } )*
                None
            }
        }

        impl Page {
            /// What the core gives for the feature with this name. `None` when there's no such feature, or when it isn't a page of it.
            pub fn of(feature: &str, page: Parcel) -> Option<Self> {
                $( $(#[$only])* if feature == <$feature as Feature>::NAME {
                    return page.open().map(Self::$name);
                } )*
                None
            }
        }

        /// A new one of each feature, for a new core.
        #[allow(clippy::vec_init_then_push, reason = "a line can be left out")]
        pub fn all() -> Vec<Boxed> {
            let mut all = Vec::new();
            $( $(#[$only])* all.push(Boxed::new(<$feature as Feature>::new(Random::system()))); )*
            all
        }
    };
}
