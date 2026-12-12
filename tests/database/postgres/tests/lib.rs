#[allow(warnings, unused)]
mod db;
mod utils;

use db::*;
use utils::*;

#[test]
fn list_updates_accept_enum_values_and_scalar_batches() {
    let _: some_model::SetParam = some_model::enum_list::set(vec![SomeEnum::A, SomeEnum::B]);
    let _: another_model::SetParam =
        another_model::string_array::push(vec!["one".to_owned(), "two".to_owned()]);
}
