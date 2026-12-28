use rack_graph::{Cable, KnobMap, ModuleEntry, Patch, Place, Socket, position_to_value};
use rackkit_core::prelude::Param;

use crate::kinds::{self, Kind};
use crate::placing::{Taken, first_free, nearest_free};

/// The patch in the window. Every change keeps it valid, so the engine can always play it.
#[derive(Default)]
pub struct Rack {
    patch: Patch,
}

impl Rack {
    /// Takes a patch that the engine accepts and gives each module a place of its own.
    pub fn new(mut patch: Patch) -> Self {
        let mut taken = Vec::new();
        for module in &mut patch.modules {
            let columns = kinds::kind(&module.kind).layout.columns;
            let place = match module.place {
                Some(place) => nearest_free(&taken, place, columns),
                None => first_free(&taken, columns),
            };
            module.place = Some(place);
            taken.push(Taken { place, columns });
        }
        Self { patch }
    }

    pub fn patch(&self) -> &Patch {
        &self.patch
    }

    /// The modules with their kinds and places.
    pub fn modules(&self) -> impl Iterator<Item = (&ModuleEntry, &'static Kind, Place)> {
        self.patch.modules.iter().map(|module| {
            let place = module.place.expect("each module got a place");
            (module, kinds::kind(&module.kind), place)
        })
    }

    pub fn kind_of(&self, module: u16) -> Option<&'static Kind> {
        let entry = self.patch.modules.iter().find(|entry| entry.id == module)?;
        Some(kinds::kind(&entry.kind))
    }

    pub fn add(&mut self, kind: &Kind) -> u16 {
        let place = first_free(&self.taken(None), kind.layout.columns);
        let id = self.patch.add(kind.spec.key);
        if let Some(module) = self.entry(id) {
            module.place = Some(place);
        }
        id
    }

    /// Removes a module with its cables.
    pub fn remove(&mut self, module: u16) {
        self.patch.modules.retain(|entry| entry.id != module);
        self.patch.cables.retain(|cable| cable.from.module != module && cable.to.module != module);
        self.patch.knobs.retain(|knob| knob.module != module);
    }

    /// Moves a module as close to `wanted` as the others let it.
    pub fn move_to(&mut self, module: u16, wanted: Place) {
        let Some(kind) = self.kind_of(module) else { return };
        let place = nearest_free(&self.taken(Some(module)), wanted, kind.layout.columns);
        if let Some(entry) = self.entry(module) {
            entry.place = Some(place);
        }
    }

    /// The cable in this input.
    pub fn cable_into(&self, module: u16, input: &str) -> Option<&Cable> {
        self.patch.cables.iter().find(|cable| cable.to.module == module && cable.to.key == input)
    }

    /// Plugs a cable in. An input holds one cable, so the one that was there comes out.
    pub fn connect(&mut self, from: (u16, &str), to: (u16, &str)) {
        self.disconnect(to);
        self.patch.connect(from, to);
    }

    pub fn disconnect(&mut self, to: (u16, &str)) {
        let input = Socket::new(to.0, to.1);
        self.patch.cables.retain(|cable| cable.to != input);
    }

    pub fn value(&self, module: &ModuleEntry, param: &Param) -> f32 {
        module.params.get(param.key()).copied().unwrap_or_else(|| param.display())
    }

    pub fn turn(&mut self, module: u16, key: &str, value: f32) {
        if let Some(entry) = self.entry(module) {
            entry.params.insert(key.into(), value);
        }
    }

    /// Turns the knobs that follow a MIDI controller, as the engine does too.
    pub fn turn_mapped(&mut self, controller: u8, position: f32) {
        for knob in self.patch.knobs.clone() {
            if knob.controller == controller
                && let Some(kind) = self.kind_of(knob.module)
                && let Some(param) = kind.param(&knob.key)
            {
                self.turn(knob.module, &knob.key, position_to_value(param, position));
            }
        }
    }

    pub fn controller_of(&self, module: u16, key: &str) -> Option<u8> {
        let mut knobs = self.patch.knobs.iter();
        knobs.find(|knob| knob.module == module && knob.key == key).map(|knob| knob.controller)
    }

    /// Lets a knob follow a MIDI controller, or none.
    pub fn follow(&mut self, module: u16, key: &str, controller: Option<u8>) {
        self.patch.knobs.retain(|knob| knob.module != module || knob.key != key);
        if let Some(controller) = controller {
            self.patch.knobs.push(KnobMap { controller, module, key: key.into() });
        }
    }

    fn entry(&mut self, module: u16) -> Option<&mut ModuleEntry> {
        self.patch.modules.iter_mut().find(|entry| entry.id == module)
    }

    fn taken(&self, except: Option<u16>) -> Vec<Taken> {
        let others = self.modules().filter(|(module, ..)| Some(module.id) != except);
        others.map(|(_, kind, place)| Taken { place, columns: kind.layout.columns }).collect()
    }
}
