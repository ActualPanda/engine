use std::any::TypeId;

use crate::component::Component;

pub trait QueryData {
    fn to_vec() -> Vec<TypeId>;

    fn has_type<QueryType>(&self) -> bool
    where
        QueryType: Component + 'static;
}

macro_rules! query_data_impl {
    ( $head_generic:ident $(, $tail_generic:ident )+ ) => {
        impl< $head_generic $(, $tail_generic )+ > QueryData for ($head_generic $(, $tail_generic )+)
            where
                $head_generic : Component + 'static,
                $( $tail_generic : Component + 'static ),+
        {
            fn to_vec() -> Vec<TypeId> {
                vec![ TypeId::of::<$head_generic>() $(, TypeId::of::<$tail_generic>() )* ]
            }

            fn has_type<QueryType>(&self) -> bool {
                let t = TypeId::of::<QueryType>();
                t == TypeId::of::<$head_generic>() $(&& t == TypeId::of::<$tail_generic>() )*
            }
        }
    };
    ( $generic:ident ) => {
        impl<$generic> QueryData for $generic
            where
                $generic : Component + 'static
        {
            fn to_vec() -> Vec<TypeId> {
                vec![ TypeId::of::<$generic>() ]
            }

            fn has_type<QueryType>(&self) -> bool {
                TypeId::of::<$generic>() == TypeId::of::<QueryType>()
            }
        }

        impl<$generic> QueryData for ($generic,)
            where
                $generic : Component + 'static
        {
            fn to_vec() -> Vec<TypeId> {
                vec![ TypeId::of::<$generic>() ]
            }

            fn has_type<QueryType>(&self) -> bool {
                TypeId::of::<$generic>() == TypeId::of::<QueryType>()
            }
        }

    }
}

query_data_impl!(A);
query_data_impl!(A, B);
query_data_impl!(A, B, C);
query_data_impl!(A, B, C, D);
query_data_impl!(A, B, C, D, E);
query_data_impl!(A, B, C, D, E, F);
query_data_impl!(A, B, C, D, E, F, G);
