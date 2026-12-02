import gleam/dict
import gleam/int
import gleam/list
import gleam/option.{None, Some}
import gleam/result
import gleam/string
import simplifile.{read}

pub fn main() -> Nil {
  let assert Ok(lines) = read("input.txt")

  let ids =
    lines
    |> string.trim
    |> string.split("\n")
    |> list.map(fn(x) { result.unwrap(int.parse(x), 0) })

  let inc = fn(x) {
    case x {
      Some(x) -> x + 1
      None -> 1
    }
  }

  let counts =
    list.fold(ids, dict.new(), fn(acc, x) { dict.upsert(acc, x, inc) })

  let ids =
    ids
    |> list.unique
    |> list.sort(fn(a, b) {
      int.compare(
        result.unwrap(dict.get(counts, b), 0),
        result.unwrap(dict.get(counts, a), 0),
      )
    })

  ids |> list.take(3) |> list.fold(1, int.multiply) |> echo
  ids |> list.reverse |> list.take(3) |> list.fold(1, int.multiply) |> echo

  Nil
}
