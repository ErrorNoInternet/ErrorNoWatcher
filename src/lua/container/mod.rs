pub mod click;
pub mod item_stack;

use azalea::container::handle::{ContainerHandle, ContainerHandleRef};
use click::operation_from_table;
use item_stack::ItemStack;
use mlua::{Error, Table, UserData, UserDataFields, UserDataMethods};

pub struct Container(pub ContainerHandle);

impl UserData for Container {
    fn add_fields<F: UserDataFields<Self>>(f: &mut F) {
        f.add_field_method_get("id", |_, this| Ok(this.0.id()));

        f.add_field_method_get("menu", |_, this| {
            this.0
                .menu()
                .map(|m| format!("{m:?}"))
                .map_err(Error::external)
        });

        f.add_field_method_get("contents", |_, this| {
            Ok(this.0.menu().ok().map(|menu| {
                menu.contents()
                    .into_iter()
                    .map(ItemStack)
                    .collect::<Vec<_>>()
            }))
        });
    }

    fn add_methods<M: UserDataMethods<Self>>(m: &mut M) {
        m.add_method(
            "click",
            |_, this, (operation, operation_type): (Table, Option<u8>)| {
                this.0
                    .click(operation_from_table(&operation, operation_type)?);
                Ok(())
            },
        );
    }
}

pub struct ContainerRef(pub ContainerHandleRef);

impl UserData for ContainerRef {
    fn add_fields<F: UserDataFields<Self>>(f: &mut F) {
        f.add_field_method_get("id", |_, this| Ok(this.0.id()));

        f.add_field_method_get("menu", |_, this| {
            this.0
                .menu()
                .map(|m| format!("{m:?}"))
                .map_err(Error::external)
        });

        f.add_field_method_get("contents", |_, this| {
            Ok(this.0.menu().ok().map(|menu| {
                menu.contents()
                    .into_iter()
                    .map(ItemStack)
                    .collect::<Vec<_>>()
            }))
        });
    }

    fn add_methods<M: UserDataMethods<Self>>(m: &mut M) {
        m.add_method("close", |_, this, (): ()| {
            this.0.send_close();
            Ok(())
        });

        m.add_method(
            "click",
            |_, this, (operation, operation_type): (Table, Option<u8>)| {
                this.0
                    .click(operation_from_table(&operation, operation_type)?);
                Ok(())
            },
        );
    }
}
