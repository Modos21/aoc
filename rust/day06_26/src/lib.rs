mod task;

#[cfg(test)]
mod tests {
    use framework::testfile;
    use std::str::FromStr;
    use crate::task::Connections;

    #[test]
    fn test_parsing() {
        let input = Connections::from_str(testfile!("test1"));
        
        println!("{input:?}");
    }
}