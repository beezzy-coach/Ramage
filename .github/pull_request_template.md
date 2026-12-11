## Ticket

Closes #

## Ce que fait cette PR

<!-- 2 ou 3 phrases. Une capture d'écran si l'interface change, un spectrogramme si l'analyse change. -->

## Comment tester

1.

## Checklist

- [ ] `cargo fmt --all --check && cargo clippy --workspace -- -D warnings && cargo test --workspace` et `npm run build` (frontend) passent
- [ ] Le `TODO (RAM-0XX)` et le `#[ignore]` du test du ticket sont retirés
- [ ] Le moteur (`engine/`) n'a toujours aucune dépendance externe (règle R-01)
- [ ] Aucun son contenant des voix humaines n'est conservé ni publié (règle R-02)
- [ ] Pas de secret commité
