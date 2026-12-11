# Developer keys — testing your mod on ordinary servers

On servers that don't send a policy (most servers that aren't ours), **only mods approved by 月蝕** are enabled. An unapproved mod stops on the mod screen with "Not approved — disabled on this server". In single player, anything is enabled.

Since you can't get a mod reviewed every time while you're still building it, 月蝕 issues **developer key certificates**. Mods signed with that key are enabled like "approved mods".

## Two kinds of keys

| | Regular developer key | Dev-team key |
|---|---|---|
| Mods you sign | Treated like approved mods (same as review type manual) | Approved mod + gameplay allowed |
| Mods in the `gameplay` group | Still need review, as now (or the server's permission) | Enabled on ordinary servers without a policy (only outside the public-server block list) |
| `mc_caps` (movement, hitboxes) | Local worlds only (as now) | Local worlds + wherever the server sent caps permission (same rule as 月蝕-signed mods) |
| Shown on the mod screen | "In development · name" | "Dev team · name" |
| Default certificate lifetime | 90 days | 180 days |
| How to get one | Apply on the dashboard → an operator approves | Issued by operators only |

What doesn't change with either key:

- **The policy the server sends wins.** If the server blocks gameplay, the mod is disabled even with a dev-team key. If the server accepts only its allow list (without turning on "approved mods too"), it's disabled.
- On the **public-server block list** (named large public servers), gameplay mods are not enabled.
- **Revocation takes effect immediately.** When a dev_id goes onto 月蝕's revocation list, every mod signed with that key is disabled — even in single player.

## Steps

1. **Create a key**

   ```
   mc189 dev keygen
   ```

   The private key stays only in your computer's config folder (`~/.config/mc189rs/caps/devkey/dev.key`, permissions 600), and only **one line with the public key** is printed. If a key already exists it is not overwritten; its public key is shown again. To see it later, use `mc189 dev pubkey`.

2. **Apply**: on the web page "Apply for a developer key" (`/mods/devkey`), paste a name (what the mod screen will show) and your public key. **Never paste the private key (`dev.key`).**

3. **Install the certificate**: once issued, download the certificate (`*.mc189cert`) from the "My developer keys" table on the same page and run

   ```
   mc189 dev cert install d1a2b3c4d5.mc189cert
   ```

   If the certificate's public key differs from this computer's developer key, it is not installed. Check the state with `mc189 dev status`.

4. **Building signs automatically**: when a certificate is present, `mc189 mod build`, `mc189 mod install` and `mc189 mod dev` write `mod.wasm.devsig` next to the mod (when installing, it is written before the wasm so hot reload never sees an old signature).
   To do it by hand, `mc189 dev sign mod.wasm [--days 14]`; to check, `mc189 dev verify mod.wasm`.

5. **Giving it to others**: hand over the `.wasm` and the `.devsig` **together**. The `.devsig` contains the certificate, so the recipient's game checks the "月蝕 → certificate → mod" chain as is.

## Signature lifetime

- A mod development signature lasts **14 days** by default, 30 days at most, and never beyond the certificate's lifetime. When it expires, build again (or run `mc189 dev sign`).
- If even one bit of the bytes changes, the signature no longer matches (the `sha256` is inside the signature). A fixed build is signed again — `mod build` does it for you.
- The signature records the **groups the mod uses** (taken from its imports). If the mod uses a group not in the signature, it doesn't count as approved.

## On the mod screen

- An enabled developer-key mod shows "In development · name" / "Dev team · name" next to its switch.
- In the expanded "Info", the "Signature" line shows the dev_id and the "Approval" line shows "Approved by developer key".
- If the chain doesn't match (forged certificate, different key, expired, file changed), it shows "Dev signature mismatch (reason)" and is treated exactly like an unsigned mod.

## Don't

- Don't give your private key to anyone or push it to a repository. Mods signed with that key are enabled **in your name**, and if it leaks 月蝕 revokes the certificate (and every mod you signed with it is disabled too).
- Developer keys are for testing. Mods you distribute publicly go through review as now ([rules.md](rules.md), "Upload a version" on the mod site).
- The forbidden features in [rules.md](rules.md) are not unlocked by a developer key either — functions that don't exist still don't exist.
