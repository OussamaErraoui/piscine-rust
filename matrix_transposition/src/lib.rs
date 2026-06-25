#[derive(Debug,PartialEq,Eq)]
pub struct Matrix(pub(i32, i32),pub (i32, i32));

pub fn transpose(matrix: Matrix) -> Matrix {
    let ((a , b) ,(c , d)) = (matrix.0 , matrix.1) ; Matrix((a , c), (b , d))
}