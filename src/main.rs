use std::cmp::Ordering;

// Menor distância de dois arrays
// João estava participando de uma competição de programação e lhe foi dado um problema em que ele tinha que encontrar a menor distância entre dois números de dois arrays.

// Um exemplo seria:

// Array 1 -> [-1, 5]
// Array 2 -> [26, 6]
// A menor distância seria a combinação do número 5 do array 1 com o número 6 do array 2, que seria 1 de distância.

// Instruções
// Use arrays com tamanho maiores ou iguais a 10 números.
// De preferência, coloque o código em um arquivo único, para que seja possível executar online e coloque o link do site que executa. Ex: playcode.io/javascript

fn main() {
    let a1 = vec![42, 7, 89, 16, 55, 3, 74, 61, 28, 97];
    let a2 = vec![14, 83, 29, 64, 9, 72, 38, 50, 11, 95];

    let result = min_difference_pair(a1, a2);

    println!("{:?}", result)
}

fn min_difference_pair(mut a1: Vec<i32>, mut a2: Vec<i32>) -> [i32; 2] {
    assert!(
        !a1.is_empty() || !a2.is_empty(),
        "input slices must not be empty"
    );

    if a1.len() == 1 && a2.len() == 1 {
        return [a1[0], a2[0]];
    }

    let mut i = 0;
    let mut j = 0;
    let mut smallest_difference = (a1[0] - a2[0]).abs();
    let mut result = [a1[0], a2[0]];

    a1.sort();
    a2.sort();

    while i < a1.len() && j < a2.len() {
        let diff = (a1[i] - a2[j]).abs();

        if diff < smallest_difference {
            smallest_difference = diff;
            result = [a1[i], a2[j]];
        }

        match a1[i].cmp(&a2[j]) {
            Ordering::Less => i += 1,
            Ordering::Equal => break,
            Ordering::Greater => j += 1,
        }
    }

    result
}
