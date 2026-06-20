fn main() {
   let x = 5;
   
   if x == true {
    println!("it's true")
   }
}

#[cfg(test)]
mod test {
    #[test]
    fn two_plus_two() {
        assert_eq!(2 + 2, 4)
    }
}
