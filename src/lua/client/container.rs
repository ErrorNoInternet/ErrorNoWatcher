use azalea::{
    BlockPos, Client as AzaleaClient,
    container::{OpenContainerError, handle::ContainerHandle},
    entity::inventory::Inventory,
    inventory::{Menu, Player, SlotList},
    protocol::packets::game::ServerboundSetCarriedItem,
};
use mlua::{Error, Lua, Result, UserDataRef, Value};

use super::{Client, Container, ContainerRef, ItemStack, Vec3, from_azalea};
use crate::unpack;

pub fn container(_lua: &Lua, client: &Client) -> Result<ContainerRef> {
    Ok(ContainerRef(from_azalea(client.get_container())?))
}

pub fn held_item(_lua: &Lua, client: &Client) -> Result<ItemStack> {
    Ok(ItemStack(from_azalea(client.get_held_item())?))
}

pub fn get_held_slot(_lua: &Lua, client: &Client) -> Result<u8> {
    Ok(from_azalea(client.component::<Inventory>())?.selected_hotbar_slot)
}

#[allow(clippy::too_many_lines)]
pub fn menu(lua: &Lua, client: &Client) -> Result<Value> {
    fn from_slot_list<const N: usize>(slot_list: SlotList<N>) -> Vec<ItemStack> {
        slot_list
            .iter()
            .map(|item_stack| ItemStack(item_stack.to_owned()))
            .collect::<Vec<_>>()
    }

    let table = lua.create_table()?;
    match from_azalea(client.menu())? {
        Menu::Player(Player {
            craft_result,
            craft,
            armor,
            inventory,
            offhand,
        }) => {
            table.set("type", 0)?;
            table.set("craft_result", ItemStack(craft_result))?;
            table.set("craft", from_slot_list(craft))?;
            table.set("armor", from_slot_list(armor))?;
            table.set("inventory", from_slot_list(inventory))?;
            table.set("offhand", ItemStack(offhand))?;
        }
        Menu::Generic9x3 { contents, player } => {
            table.set("type", 3)?;
            table.set("contents", from_slot_list(contents))?;
            table.set("player", from_slot_list(player))?;
        }
        Menu::Generic9x6 { contents, player } => {
            table.set("type", 6)?;
            table.set("contents", from_slot_list(contents))?;
            table.set("player", from_slot_list(player))?;
        }
        Menu::Crafting {
            result,
            grid,
            player,
        } => {
            table.set("type", 13)?;
            table.set("result", ItemStack(result))?;
            table.set("grid", from_slot_list(grid))?;
            table.set("player", from_slot_list(player))?;
        }
        Menu::Hopper { contents, player } => {
            table.set("type", 17)?;
            table.set("contents", from_slot_list(contents))?;
            table.set("player", from_slot_list(player))?;
        }
        Menu::Merchant {
            payments,
            result,
            player,
        } => {
            table.set("type", 20)?;
            table.set("payments", from_slot_list(payments))?;
            table.set("result", ItemStack(result))?;
            table.set("player", from_slot_list(player))?;
        }
        Menu::ShulkerBox { contents, player } => {
            table.set("type", 21)?;
            table.set("contents", from_slot_list(contents))?;
            table.set("player", from_slot_list(player))?;
        }
        _ => return Ok(Value::Nil),
    }
    Ok(Value::Table(table))
}

pub async fn open_container_at(
    _lua: Lua,
    client: UserDataRef<Client>,
    position: Vec3,
) -> Result<Option<Container>> {
    let client = unpack!(client);

    #[allow(clippy::cast_possible_truncation)]
    match client
        .open_container_at(BlockPos::new(
            position.x as i32,
            position.y as i32,
            position.z as i32,
        ))
        .await
    {
        Ok(container) => Ok(Some(Container(container))),
        Err(OpenContainerError::Timeout | OpenContainerError::InventoryOpen) => Ok(None),
        Err(error) => Err(Error::external(error)),
    }
}

pub fn open_inventory(_lua: &Lua, client: &Client, (): ()) -> Result<Option<Container>> {
    let inventory = from_azalea(client.component::<Inventory>())?;
    Ok(
        (inventory.id == 0)
            .then(|| Container(ContainerHandle::new(0, AzaleaClient::clone(client)))),
    )
}

pub fn set_held_slot(_lua: &Lua, client: &mut Client, slot: u8) -> Result<()> {
    if slot > 8 {
        return Ok(());
    }

    from_azalea(client.query_self::<&mut Inventory, _>(|mut inventory| {
        if inventory.selected_hotbar_slot != slot {
            inventory.selected_hotbar_slot = slot;
        }
    }))?;
    client.write_packet(ServerboundSetCarriedItem {
        slot: u16::from(slot),
    });

    Ok(())
}
