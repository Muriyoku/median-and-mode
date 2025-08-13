use std::collections::HashMap;
fn main() {
   let mut mode_hash: HashMap<i64, i64> = HashMap::new();

   let mut vec: Vec<Vec<i64>> = vec![
    vec![3, 1, 4, 1, 5],
    vec![10, 2, 8, 4],
    vec![-5, -1, -3, -2, -4],
    vec![-2, -1, 0, 1],
    vec![2, 2, 2, 2, 2, 2],
    vec![1, 2, 3, 4, 5, 6, 7],
    vec![9, 7, 5, 3, 1],
    vec![1_000_000_000, 2_000_000_000, -1000_000_000],
    vec![12, 4, 7, 9, 0, -3, 14],
   ];

   for v in &mut vec {
    get_median(v);
   }

   mode(vec![1,1,4,42,2,131,11,1,1,2], &mut mode_hash);
}

fn get_median(v: &mut Vec<i64>) {
    v.sort();

    let v_length: usize = v.len();
    let v_middle: usize = &v_length / 2;

    if v_length % 2 == 1 {
        let median: Option<&i64>  = v.get(v_middle);

        match median {
            Some(median) => {
                println!("The median is {}", median);
                println!("The array sorted is {:?}", v);
            },
            None => println!("An Error occurried"), 
        };

    } else {
        // I do not understand why the v_middle owner is not passed to get method
        let current_num: Option<&i64> = v.get(v_middle);
        let next_num:    Option<&i64> = v.get(v_middle + 1);

        let item1: i64;
        let item2: i64;

        match current_num {
            Some(item) => item1 = *item,
            None => {
                item1 = 0;
                println!("Error on process")
            },
        };

        match next_num {
            Some(item) => item2 = *item,
            None => {
                item2 = 0;
                println!("Erro on process")
            },
        };

        
        let median: i64 = (item1 + item2) / 2;
        println!("The median is {}, and the array is {:?}", median, v);
    };

}

fn mode(v: Vec<i64>, h: &mut HashMap<i64, i64>) {
    for n in v {
        let ocurrence: &mut i64 = h.entry(n).or_insert(0);
        *ocurrence += 1; 
    }

    println!("The HashMap: {:?}", h);
} 