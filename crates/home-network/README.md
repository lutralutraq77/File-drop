# home-network

This computer's address in the home network, even with a VPN on.

```rust
for home in home_network::homes() {
    println!("reach everyone at {}", home.everyone());
}
```

---

From: [Driftclash](https://github.com/lutralutraq77/Driftclash), src/adapters.rs, at commit `79c5280`\
Licence: your own code, no licence file in the app it is from\
Tested: 6 tests on Linux. The Windows half was not run here
