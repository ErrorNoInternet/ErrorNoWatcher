use matrix_sdk::{room::RoomMember, ruma::events::room::power_levels::UserPowerLevel};
use mlua::{UserData, UserDataFields};

pub struct Member(pub RoomMember);

impl UserData for Member {
    fn add_fields<F: UserDataFields<Self>>(f: &mut F) {
        f.add_field_method_get("id", |_, this| Ok(this.0.user_id().to_string()));
        f.add_field_method_get("name", |_, this| Ok(this.0.name().to_owned()));
        f.add_field_method_get("power_level", |_, this| {
            Ok(match this.0.power_level() {
                UserPowerLevel::Int(level) => i64::from(level),
                // room creators in version 12+ have infinite power, so they get
                // the largest number Lua can represent
                _ => i64::MAX,
            })
        });
    }
}
