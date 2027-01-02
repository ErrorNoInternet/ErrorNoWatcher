#![allow(clippy::needless_pass_by_value)]

use std::sync::Arc;

use anyhow::Result;
use azalea::{
    buf::Ctx,
    local_player::WorldHolder,
    packet::{
        config::ReceiveConfigPacketEvent, game::ReceiveGamePacketEvent,
        login::ReceiveLoginPacketEvent,
    },
    protocol::packets::{ProtocolPacket, login::ClientboundLoginPacket},
};
use bevy_app::{App, First, Plugin};
use bevy_ecs::{
    message::MessageReader,
    system::{Query, ResMut},
};
use log::error;
use parking_lot::Mutex;

use super::recorder::Recorder;

pub struct RecordPlugin {
    pub recorder: Arc<Mutex<Option<Recorder>>>,
}

impl Plugin for RecordPlugin {
    fn build(&self, app: &mut App) {
        let recorder = self.recorder.lock().take();
        if let Some(recorder) = recorder {
            app.insert_resource(recorder)
                .add_systems(First, record_login_packets)
                .add_systems(First, record_configuration_packets)
                .add_systems(First, record_game_packets);
        }
    }
}

fn record_login_packets(
    recorder: Option<ResMut<Recorder>>,
    mut events: MessageReader<ReceiveLoginPacketEvent>,
) {
    if let Some(mut recorder) = recorder {
        for event in events.read() {
            let mut packet = event.packet.as_ref().clone();
            if recorder.should_ignore_compression {
                match &mut packet {
                    ClientboundLoginPacket::SetupCompression(_) => continue,
                    ClientboundLoginPacket::ApplyOptions(packet) => {
                        packet.options.compression = false;
                    }
                    ClientboundLoginPacket::LoginFinished(packet) => {
                        packet.options.compression = false;
                    }
                    _ => {}
                }
            }

            if let Err(error) = recorder.save_packet(&packet, Ctx::default()) {
                error!("failed to record login packet: {error:?}");
            }
        }
    }
}

fn record_configuration_packets(
    recorder: Option<ResMut<Recorder>>,
    mut events: MessageReader<ReceiveConfigPacketEvent>,
    worlds: Query<&WorldHolder>,
) {
    if let Some(mut recorder) = recorder {
        for event in events.read() {
            if let Err(error) = save_packet(&mut recorder, event.packet.as_ref(), worlds) {
                error!("failed to record configuration packet: {error:?}");
            }
        }
    }
}

fn record_game_packets(
    recorder: Option<ResMut<Recorder>>,
    mut events: MessageReader<ReceiveGamePacketEvent>,
    worlds: Query<&WorldHolder>,
) {
    if let Some(mut recorder) = recorder {
        for event in events.read() {
            if let Err(error) = save_packet(&mut recorder, event.packet.as_ref(), worlds) {
                error!("failed to record game packet: {error:?}");
            }
        }
    }
}

fn save_packet<T: ProtocolPacket>(
    recorder: &mut Recorder,
    packet: &T,
    worlds: Query<&WorldHolder>,
) -> Result<()> {
    let world = worlds.iter().next().map(|world| world.shared.read());
    let ctx = world
        .as_ref()
        .map_or_else(Ctx::default, |world| Ctx::new(&world.registries));
    recorder.save_packet(packet, ctx)
}
