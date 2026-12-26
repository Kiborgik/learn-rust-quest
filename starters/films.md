# Films

Small pictures that show what an error means. A film plays when you meet an error for the
first time, and with `e`. A new film needs no new code. Try it with `cargo run -- show E0382`.

- `{1}` is the first name in the message of the compiler, `{2}` the second one. After a `|` comes
  the word that is used if there is none.
- Boxes stand from left to right, at most three. The other lines use their numbers.

| Line | What happens |
|---|---|
| `box name = content` | a box, with or without content |
| `move 1 > 2` | the content goes to another box, and its old box is empty |
| `bounce 1 > 2` | the content wants to go there, but it comes back |
| `change 1 = new` | the box gets a new content |
| `arrow 1 > 2 &mut` | an arrow to the next box, with a sign |
| `cut 1 > 2` | the arrow breaks |
| `lock 1` | the box can't change |
| `gone 1` | the box disappears |
| `mark 1 words` | red words under a box |

## E0382

- box {1|value} = data
- box new owner
- move 1 > 2
- mark 1 empty now

## E0505

- box borrower
- box {1|value} = data
- box new owner
- arrow 1 > 2 &
- move 2 > 3
- cut 1 > 2
- mark 1 points at nothing

## E0507

- box {1|value} = data
- box borrower
- arrow 2 > 1 &
- bounce 1 > 2
- mark 2 only borrowed

## E0499

- box writer 1
- box {1|value} = data
- box writer 2
- arrow 1 > 2 &mut
- arrow 3 > 2 &mut
- cut 3 > 2
- mark 3 one at a time

## E0502

- box one borrow
- box {1|value} = data
- box other borrow
- arrow 1 > 2 &
- arrow 3 > 2 &mut
- cut 3 > 2
- mark 3 read or write

## E0506

- box borrower
- box {1|value} = old
- arrow 1 > 2 &
- lock 2
- change 2 = new
- mark 2 still borrowed

## E0597

- box borrower
- box {1|value} = data
- arrow 1 > 2 &
- gone 2
- cut 1 > 2
- mark 1 points at nothing

## E0515

- box caller
- box {1|local value} = data
- arrow 1 > 2 &
- gone 2
- cut 1 > 2
- mark 1 points at nothing

## E0716

- box borrower
- box no name = data
- arrow 1 > 2 &
- gone 2
- cut 1 > 2
- mark 1 points at nothing

## E0373

- box thread
- box {1|value} = data
- arrow 1 > 2 &
- gone 2
- cut 1 > 2
- mark 1 still running

## E0384

- box {1|value} = 1
- lock 1
- change 1 = 2
- mark 1 it has no mut

## E0594

- box {1|value} = 1
- lock 1
- change 1 = 2
- mark 1 read only

## E0596

- box writer
- box {1|value} = data
- lock 2
- arrow 1 > 2 &mut
- cut 1 > 2
- mark 2 it has no mut

## E0308

- box place for {1|a type}
- box you give = {2|another type}
- bounce 2 > 1
- mark 2 doesn't fit

## E0277

- box needs {2|a trait}
- box you give = {1|a type}
- bounce 2 > 1
- mark 2 can't do that

## E0599

- box {2|the type}
- box you call = {1|a method}
- bounce 2 > 1
- mark 1 has no such method

## E0106

- box one text = a
- box result
- box other text = b
- arrow 2 > 1 ?
- arrow 2 > 3 ?
- mark 2 from which one?

## E0004

- box your arms
- box the value = {1|one case}
- bounce 2 > 1
- mark 2 no arm for it

## E0063

- box {2|the struct}
- box {1|a field} = ?
- move 2 > 1
- mark 2 still missing

## E0282

- box {1|value} = ?
- change 1 = u32
- change 1 = String
- change 1 = ?
- mark 1 which type?

## E0381

- box {1|value}
- box you read it
- arrow 2 > 1 ?
- mark 1 still empty

## E0425

- box names here
- box you write = {1|a name}
- bounce 2 > 1
- mark 2 nobody knows it
