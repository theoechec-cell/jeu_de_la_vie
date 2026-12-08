use crate::affichage::affiche;

fn main() {
    exo1();
    exo2();
    exo3tableau();
    affiche(GRILLE1);
    evolution(GRILLE1, 50);
    

    let vivante = true;
    let voisins = 3;
    if ((vivante) && (voisins == 3 || voisins == 2)) || ((!vivante)&&(voisins==3)) {
        println!("survie!");

    }
    else {
        println!("Mort");
    }
}
fn exo1() {
    let cellules = [true, false, true, true, false];

    let mut compteur = 0;
    let mut cmpt2= 0 ;

    loop {
       if cmpt2 == cellules.len() {
        break;
       }
       if cellules[cmpt2] {
            compteur +=1; 
        }
       cmpt2 +=1;
    }
    println!("{}", compteur)
}
fn exo2() {
        let cellules = [true, false, true, true, false];
        let mut compteur =0;
        for x in cellules {
            if x {
                compteur +=1;
            }
        }
        println!("{}",compteur)
}
//on vas maintenant travailler sur une grille
//Écris une fonction exo3() qui compte le nombre total de cellules vivantes dans cette grille
fn exo3tableau() {
    let grille = [
    [true, false, true, false],
    [false, true, true, false],
    [true, false, false, true],
];
    let mut nbrcel = 0;
    for ligne in grille {
        for x in ligne{
            if x {
                nbrcel +=1;

            }
        }
    }
    println!("{}",nbrcel)
}




//renvoyer le nombre de cellules vivantes parmi les huit voisines de grille[i][j], sans compter la cellule elle-même.


        const GRILLE1:[[bool;15];15] = [[false; 15]; 15];
    
   

fn cmptvoisines(i:usize,j:usize,grille:[[bool;15];15])-> i32{
    let mut cmpt=0;
    if grille[i-1][j-1] {
        cmpt+=1
    }
    if grille[i-1][j] {
        cmpt+=1
    }
if grille[i-1][j+1] {
        cmpt+=1
    }
if grille[i+1][j-1] {
        cmpt+=1
    }
if grille[i+1][j] {
        cmpt+=1
    }
if grille[i+1][j+1] {
        cmpt+=1
    }
    if grille[i][j+1] {
        cmpt+=1
    }
    if grille[i][j-1] {
        cmpt+=1
    }
    cmpt
}

//prochaine étape fonction qui prend une grille et qui renvoie une grille au temps +1

fn fctiteree(grille:[[bool;15];15])->  [[bool;15];15]  { 
    let mut grille2 = [[false; 15]; 15];
    for i in 1..grille.len()-1 {
        for j in 1..grille[i].len()-1 {
            
                if ( (cmptvoisines(i,j,grille)== 2)||(cmptvoisines(i,j,grille)== 3))  && (grille[i][j]== true) {
                    grille2[i][j]=true;
                }
                else if (cmptvoisines(i,j,grille)==3) && (grille[i][j]==false) {
                    grille2[i][j]=true;
                    
                }
                
            }
 
        }
        grille2
    }




mod affichage;

// maintenant on fait faire de l'affichage
fn evolution (grille:[[bool;15];15],iterations:u32){
    
    let mut cmpt=0;
    let mut _grille_=grille;
    //on modifie la grille vide pour faire apparaitre un symbol marrant
    _grille_[9][10] = true;
_grille_[9][11] = true;
_grille_[10][9] = true;
_grille_[10][10] = true;
_grille_[11][10] = true;

    loop {
        if cmpt == iterations-1 {
             break;
        }
        affiche(_grille_);
        std::thread::sleep(std::time::Duration::from_millis(500));//attend histoire qu'on voit bien lagrille s'afficher dans le temrinal
        _grille_=fctiteree(_grille_);
        print!("\x1b[2J\x1b[H"); //efface le terminal
        cmpt+=1;

     
    }
    

}

