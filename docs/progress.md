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
   - Toolkits: measured, waits for the owner's choice. See [toolkits.md](toolkits.md)
   - Every main screen in the real stack: open
3. Refine the front end: open
4. Write the spec outline: open
5. Check the spec against the front end: open
6. Build one feature at a time: open
7. Test the whole product: open
8. Verify and release: open
9. Learn and plan the next round: open

## Approvals

1. The brief, with the one-time check when two devices first meet: 29 December 2026
2. The brief again, with Tailscale added and Twingate left for later: 29 December 2026. The owner added the same day that it has to work on the home network (LAN)
3. The brief again, with must-haves 11 (what a VPN changes), 12 (choosing the folder) and 13 (as light as possible): 29 December 2026
