# Contributing to NexaDesk

## Before changing code

- Read `README.md`, `DEVELOPMENT_STATUS.md` and the relevant architecture decision record.
- Work only within the current phase unless an issue explicitly approves scope expansion.
- Do not copy upstream source without recording its commit, license and provenance.

## Branches and commits

- Use `phase/N-short-name` branches.
- Use Conventional Commit style: `type(scope): summary`.
- Examples: `docs(phase-1): define controller haptics contract`, `feat(controller): detect SDL gamepads`.
- Keep commits focused and build/test evidence with the change.

## Every feature change must update

- Tests.
- `DEVELOPMENT_STATUS.md`.
- `CHANGELOG.md`.
- Relevant phase execution record.
- Architecture decision records when design changes.
- Compliance inventory when dependencies or upstream code change.

## Safety and privacy

Do not add hidden remote access, arbitrary shell execution, keylogging, credential collection or mechanisms that bypass OS security and permission prompts. Remote sessions must be visible, authenticated, scoped and revocable.
