use super::{
    Game,
    id::{Id, Namespace},
    paws::Paws,
    helper::Helper,
    upgrade::Upgrade,
};

/// A helper as shown in the shop.
#[derive(Debug, Clone)]
pub(crate) struct AvailableHelper<'a> {
    pub helper: &'a Helper,
    pub namespace: &'a Namespace,
    pub owned: u32,
    pub cost: Paws,
}

/// An upgrade as shown in the shop.
#[derive(Debug, Clone)]
pub(crate) struct AvailableUpgrade<'a> {
    pub upgrade: &'a Upgrade,
    pub namespace: &'a Namespace,
}

impl Game {
    /// Returns the helpers in the shop.
    pub fn available_helpers(&self) -> impl Iterator<Item = AvailableHelper<'_>> {
        self.content
            .all::<Helper>()
            .map(|(namespace, helper)| {
                let id = Id {
                    namespace: namespace.clone(),
                    path: helper.path.clone(),
                };

                let owned = self.state.owned(&id);
                let cost = helper.next_cost(owned);
                AvailableHelper { helper, namespace, owned, cost }
            })
    }

    /// Returns the upgrades in the shop.
    pub fn available_upgrades(&self) -> impl Iterator<Item = AvailableUpgrade<'_>> {
        self.content
            .all::<Upgrade>()
            .map(|(namespace, upgrade)| AvailableUpgrade { upgrade, namespace })
    }
}
