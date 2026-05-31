
pub fn verify_ownership() {
    /*
     In Rust, ownership is a key concept that governs how memory is managed. 
     When a variable goes out of scope, its memory is automatically deallocated.
     This helps prevent memory leaks and ensures safety without needing a garbage collector.
     Example of ownership in Rust: in Heap memory, when we create a String, 
     it is stored on the heap and the variable that holds it is the owner of that memory.
    */
    let s1 = String::from("Santosh");
    let s2 = s1; // s1 is moved to s2, s1 is no longer valid

    println!("s2: {}", s2);
    // println!("s1: {}", s1); // This will cause a compile-time error

    // in case of primitives like integers, they implement the Copy trait, 
    // so they are copied rather than moved. 
    // because they live completely in the stack and are of a fixed size.
    let  x = 5;
    let mut y = x; // x is copied to y, both x and y are valid 
    y += 10 ;
    println!("x: {}", x);
    println!("y: {}", y);

}

pub fn verify_ownership_with_functions() {
    let  s1 = String::from("Santosh");
    takes_ownership(s1); // s1 is moved to the function, s1 is no longer valid
    // we can pass S1.clone() to the function to create a copy of the string and pass it to the function,
    // but it is not recommended as  it can be expensive in terms of performance.
    // println!("s1: {}", s1); // This will cause a compile-time error 

    let mut s2 = String::from("Santosh2");
    takes_mut_reference(&mut s2); // we can pass a reference to the function, s2 is still valid after the function call
    println!("s2 in parent: {}", s2);
}

fn takes_ownership(mut s1: String)  {
    s1.push_str( " Kumar");
    s1.pop();
    println!("s1: {}", s1);
    
}

fn takes_mut_reference(s1: &mut String) {
    s1.push_str("$");
    println!("s1 in function: {}", s1);
}