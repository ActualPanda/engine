extern crate proc_macro;

use proc_macro::TokenStream;

#[proc_macro_derive(Component)]
pub fn derive_component(item: TokenStream) -> TokenStream {
    let mut name: Option<String> = None;
    let mut iter = item.into_iter();
    while let Some(i) = iter.next() {
        let token = i.to_string();
        if token == "struct" || token == "enum" {
            name = Some(iter.next().unwrap().to_string());
        }
    }
    if let Some(name) = name {
        format!("impl engine::ecs::component::Component for {} {{}}", name)
            .parse()
            .unwrap()
    } else {
        panic!("Failed to create Component derice macro")
    }
}
