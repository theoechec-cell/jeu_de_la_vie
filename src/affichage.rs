//on vas vouloir faire une foction qui affcihe une grille donnée
pub fn affiche(_grille:[[bool;15];15]) {
    for x in _grille{
        for y in x{
            if y{
                print!("██")
            }
            else {
                print!("░░")
            }
            
        }
        println!()
    }

}

