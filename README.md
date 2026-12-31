# CRUD Notes
Notes on Solana: create, update, read, remove. Editing note can only its author. The test is running locally via LiteSVM.

## Stack
Rust, Anchor, LiteSVM

## Instructions
| Instruction | who can call | purpose |
| --- | --- | --- |
| create_note | anynone | create new note |
| update_note | author | edit text |
| read_note | anyone | returns its id and text |
| remove | author | removes by id and returns rent |

## Accounts
| Account | Seed | fields |
| --- | --- | --- |
| Note | ["note", author, note_id] | author, note_id, data, bump |

## Launch 
```bash 
anchor build
anchor test
```

## restrictions
Max len of field data(text) in Note is 300 bytes
