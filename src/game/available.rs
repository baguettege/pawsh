use super::{
    Game,
    id::{Id, Namespace},
    paws::Paws,
    producer::Producer,
    upgrade::Upgrade,
};

/// A producer as shown in the shop.
#[derive(Debug, Clone)]
pub(crate) struct AvailableProducer<'a> {
    pub producer: &'a Producer,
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
    pub fn available_producers(&self) -> impl Iterator<Item = AvailableProducer<'_>> {
        self.content
            .all::<Producer>()
            .map(|(namespace, producer)| {
                let id = Id {
                    namespace: namespace.clone(),
                    key: producer.key.clone(),
                };

                let owned = self.state.owned(&id);
                let cost = producer.next_cost(owned);
                AvailableProducer { producer, namespace, owned, cost }
            })
    }

    pub fn available_upgrades(&self) -> impl Iterator<Item = AvailableUpgrade<'_>> {
        self.content
            .all::<Upgrade>()
            .map(|(namespace, upgrade)| AvailableUpgrade { upgrade, namespace })
    }
}
