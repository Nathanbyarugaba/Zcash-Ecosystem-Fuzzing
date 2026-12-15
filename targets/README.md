# Target domains

The target registry is the source of truth. These domain pages explain what
belongs in each area and point to the first adapter boundary.

- [Zebra](zebra/README.md)
- [zcashd](zcashd/README.md)
- [Ironwood and consensus transitions](ironwood/README.md)
- [Wallet and light-client code](wallet/README.md)
- [FROST threshold signing](frost/README.md)
- [Post-quantum Zcash](pqzcash/README.md)

An entry marked `upstream` means the upstream project already documents a
matching harness. For Zebra, the adapter invokes the upstream `zebra-fuzz`
crate directly; this repository does not copy or fork it.
An entry marked `planned` is a prioritized design target, not an implemented
security claim. Where present, `maturity` records whether upstream evidence is
implemented, a prototype, a model, a specification, or only planned. This is
especially important for PQ work: current transparent Bonsai code and future
ZIP 2005 recovery designs must not be conflated.
