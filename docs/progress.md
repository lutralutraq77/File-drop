# Progress

Workflow: project-build-workflow. The pieces and their count are in [STATUS.md](STATUS.md).

## Size

**Full, with the extra checks for sensitive data.** No step is skipped.

- Who uses it: only the owner for now, maybe others later (29 December 2026)
- Sensitive data: yes, private files too (29 December 2026)

## Steps

1. Gather references and set the target: open
   - Brief: done, approved again with what a VPN changes, choosing the folder, and how light it has to be. See [brief.md](brief.md)
   - Risk test: also has to cover finding each other on Tailscale, and staying hidden on the home network while a VPN is on. Built before the brief was written, in pull request 1. Open until it has been tried on the real phone and computer. Its code is a test, not the start of the app.
   - Risks list: checked again after Tailscale was added. Draft in [risks.md](risks.md)
2. Build the mock-up: open. The owner asked to start it before the risk test's result
   - Three versions of the main screen, as a clickable web page: done. The owner picked Cards on 29 December 2026
   - The clickable mock-up with every screen, in the owner's own dark e-ink style: made. The owner's first comments, on Settings, are done
   - Toolkits: done. The owner chose GTK 4 for the computer on 29 December 2026. The phone uses Android's own views. See [toolkits.md](toolkits.md)
   - Every main screen in the real stack: made, for the computer and the phone, with made-up data. Each screen was compared with the mock-up. See [SCREENS.md](SCREENS.md)
3. Refine the front end: open. Starts when the owner has tried the screens
4. Write the spec outline: open
5. Check the spec against the front end: open
6. Build one feature at a time: open. No feature is started. The owner asked for the structure of the final apps ahead of steps 3 to 5, on 30 December 2026: made, see [ARCHITECTURE.md](ARCHITECTURE.md). It doesn't choose how files travel
7. Test the whole product: open
8. Verify and release: open
9. Learn and plan the next round: open

## Approvals

1. The brief, with the one-time check when two devices first meet: 29 December 2026
2. The brief again, with Tailscale added and Twingate left for later: 29 December 2026. The owner added the same day that it has to work on the home network (LAN)
3. The brief again, with must-haves 11 (what a VPN changes), 12 (choosing the folder) and 13 (as light as possible): 29 December 2026
