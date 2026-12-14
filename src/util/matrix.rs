use std::{
    fmt::Display,
    ops::{Index, IndexMut},
    println, writeln,
};

#[derive(Debug, PartialEq)]
pub struct Matrix<T> {
    pub rows: usize,
    pub cols: usize,
    data: Vec<T>,
}

impl<T: Clone> Matrix<T> {
    pub fn new(rows: usize, cols: usize, value: T) -> Self {
        Self {
            rows,
            cols,
            data: vec![value; rows * cols],
        }
    }
}

impl<T> Index<(usize, usize)> for Matrix<T> {
    type Output = T;

    fn index(&self, (row, col): (usize, usize)) -> &Self::Output {
        &self.data[row * self.cols + col]
    }
}

impl<T> IndexMut<(usize, usize)> for Matrix<T> {
    fn index_mut(&mut self, (row, col): (usize, usize)) -> &mut Self::Output {
        &mut self.data[row * self.cols + col]
    }
}

impl<const M: usize, const N: usize, T: Clone> From<[[T; N]; M]> for Matrix<T> {
    fn from(value: [[T; N]; M]) -> Self {
        Matrix {
            rows: M,
            cols: N,
            data: value.iter().flatten().cloned().collect(),
        }
    }
}

impl<T: std::fmt::Display> Display for Matrix<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for row in 0..self.rows {
            for col in 0..self.cols {
                if col > 0 {
                    write!(f, "  ")?;
                }
                write!(f, "{:>3}", self[(row, col)])?;
            }
            writeln!(f)?;
        }
        Ok(())
    }
}

impl Matrix<f64> {
    fn swap_rows(&mut self, a: usize, b: usize) {
        for col in 0..self.cols {
            let i = a * self.cols + col;
            let j = b * self.cols + col;
            self.data.swap(i, j);
        }
    }

    // Transform into reduced row-echelon form
    pub fn reduced_row_echelon_form(&mut self, variable_count: usize) -> Vec<usize> {
        let mut pivot_row = 0;
        let mut pivots = Vec::new();
        let epsilon = 1e-9;

        // println!("Before RREF with var count {}\n{}", variable_count, self);
        for col in 0..variable_count {
            if pivot_row == self.rows {
                break;
            }

            // Find next pivot
            let i_max = (pivot_row..self.rows).max_by(|&row_a, &row_b| {
                self[(row_a, col)]
                    .abs()
                    .total_cmp(&self[(row_b, col)].abs())
            });

            let Some(i_max) = i_max else {
                break;
            };

            if self[(i_max, col)].abs() < epsilon {
                // No pivot in this column
                continue;
            }

            // Swap pivot into position
            self.swap_rows(pivot_row, i_max);

            // Normalize pivot row
            let pivot = self[(pivot_row, col)];
            for j in 0..self.cols {
                self[(pivot_row, j)] /= pivot;
            }

            // Eliminate this column from every other row
            for i in 0..self.rows {
                if i == pivot_row {
                    continue;
                }
                let factor = self[(i, col)];
                if factor.abs() < epsilon {
                    continue;
                }

                for j in 0..self.cols {
                    self[(i, j)] -= factor * self[(pivot_row, j)];
                }
            }

            pivot_row += 1;
            pivots.push(col);
            // println!("At col: {}\n{}", col, self);
        }
        // println!("After RREF\n{}", self);

        pivots
    }

    // Check whether the system of linear equations has at least one solution
    pub fn is_consistent(&self, variable_count: usize, rhs_cols: usize) -> bool {
        let epsilon = 1e-9;
        (0..self.rows).all(|row| {
            let all_zero = (0..variable_count).all(|col| self[(row, col)].abs() < epsilon);
            let rhs_zero = (variable_count..variable_count + rhs_cols)
                .all(|col| self[(row, col)].abs() < epsilon);

            !all_zero || rhs_zero
        })
    }

    // Return a value only if the target variable is uniquely determined
    pub fn unique_variable_value(
        &self,
        target_col: usize,
        variable_count: usize,
        rhs_col: usize,
        pivot_cols: &[usize],
    ) -> Option<f64> {
        let epsilon = 1e-9;

        // Find row for the pivot
        let row = pivot_cols.iter().position(|c| *c == target_col)?;

        let independent = (0..variable_count)
            .filter(|&col| col != target_col)
            .all(|col| self[(row, col)].abs() < epsilon);

        if independent {
            Some(self[(row, rhs_col)])
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use std::assert_eq;

    use super::*;

    fn assert_matrix_eq(actual: &Matrix<f64>, expected: &Matrix<f64>) {
        assert_eq!(actual.rows, expected.rows);
        assert_eq!(actual.cols, expected.cols);

        let epsilon = 1e-9;

        for (i, (a, b)) in actual.data.iter().zip(expected.data.iter()).enumerate() {
            let x = i / actual.cols;
            let y = i % actual.cols;
            assert!(
                (a - b).abs() < epsilon,
                "Mismatch at ({}, {}): expected {}, got {}",
                x,
                y,
                b,
                a
            );
        }
    }

    #[test]
    fn test_rref_2x2() {
        let variable_count = 2;
        let mut m = Matrix::from([[2.0, 1.0, 5.0], [1.0, -1.0, 1.0]]);
        let pivots = m.reduced_row_echelon_form(variable_count);
        let expected = Matrix::from([[1.0, 0.0, 2.0], [0.0, 1.0, 1.0]]);

        assert_eq!(pivots, vec![0, 1]);
        assert_eq!(
            m.unique_variable_value(0, variable_count, variable_count, &pivots),
            Some(2.0)
        );
        assert_eq!(
            m.unique_variable_value(1, variable_count, variable_count, &pivots),
            Some(1.0)
        );
        assert_matrix_eq(&m, &expected);
        assert!(m.is_consistent(variable_count, 1));
    }

    #[test]
    fn test_rref_3x3() {
        let mut m = Matrix::from([[1., 1., 1., 6.], [2., -1., 1., 3.], [1., 2., -1., 2.]]);
        let pivots = m.reduced_row_echelon_form(3);
        let expected = Matrix::from([[1., 0., 0., 1.], [0., 1., 0., 2.], [0., 0., 1., 3.]]);

        assert_eq!(pivots, vec![0, 1, 2]);
        assert_matrix_eq(&m, &expected);
        assert!(m.is_consistent(3, 1));
    }

    #[test]
    fn test_rref_5x5() {
        let mut m = Matrix::from([
            [1., 1., 1., 1., 1., 15.],
            [1., 1., 1., 2., 1., 19.],
            [1., 1., 2., 1., 1., 18.],
            [2., 1., 1., 1., 1., 16.],
            [1., 2., 1., 1., 1., 17.],
        ]);
        let pivots = m.reduced_row_echelon_form(5);
        let expected = Matrix::from([
            [1., 0., 0., 0., 0., 1.],
            [0., 1., 0., 0., 0., 2.],
            [0., 0., 1., 0., 0., 3.],
            [0., 0., 0., 1., 0., 4.],
            [0., 0., 0., 0., 1., 5.],
        ]);

        assert_eq!(pivots, vec![0, 1, 2, 3, 4]);
        assert_matrix_eq(&m, &expected);
        assert!(m.is_consistent(5, 1));
    }

    #[test]
    fn test_rref_8x11() {
        let variable_count = 9;
        let mut m = Matrix::from([
            [1., 0., 0., 0., 0., 0., 0., 0., 0., 10606., 13707.],
            [-1., 1., 0., 0., 0., 0., 0., 0., 0., 17., -161.],
            [0., 0., 1., -1., 0., 0., 0., 0., 0., -91., 60.],
            [0., 0., 0., 0., 1., 0., 0., 0., 0., 10379., 13888.],
            [0., 0., 0., 0., 0., 1., -1., 0., 0., 0., 0.],
            [0., 0., -1., 0., 0., 0., 0., 2., -1., 0., 0.],
            [0., 0., 0., 0., 0., 0., 0., 0., 1., 9960., 13817.],
            [0., -1., 0., 2., -1., 0., 0., 0., 0., 0., 0.],
        ]);
        let pivots = m.reduced_row_echelon_form(variable_count);
        let expected = Matrix::from([
            [1., 0., 0., 0., 0., 0., 0., 0., 0., 10606., 13707.],
            [0., 1., 0., 0., 0., 0., 0., 0., 0., 10623., 13546.],
            [0., 0., 1., 0., 0., 0., 0., 0., 0., 10410., 13777.],
            [0., 0., 0., 1., 0., 0., 0., 0., 0., 10501., 13717.],
            [0., 0., 0., 0., 1., 0., 0., 0., 0., 10379., 13888.],
            [0., 0., 0., 0., 0., 1., -1., 0., 0., 0., 0.],
            [0., 0., 0., 0., 0., 0., 0., 1., 0., 10185., 13797.],
            [0., 0., 0., 0., 0., 0., 0., 0., 1., 9960., 13817.],
        ]);
        assert_eq!(
            m.unique_variable_value(7, variable_count, variable_count, &pivots),
            Some(10185.)
        );
        assert_eq!(
            m.unique_variable_value(7, variable_count, variable_count + 1, &pivots),
            Some(13797.)
        );
        assert_eq!(pivots, vec![0, 1, 2, 3, 4, 5, 7, 8]);
        assert!(m.is_consistent(variable_count, 2));
        assert_matrix_eq(&m, &expected);
    }

    #[test]
    fn rref_multiple_rhs() {
        // x + y = 5  (first RHS)
        // x - y = 1
        //
        // x + y = 8  (second RHS)
        // x - y = 2
        let variable_count = 2;
        let mut m = Matrix::from([[1.0, 1.0, 5.0, 8.0], [1.0, -1.0, 1.0, 2.0]]);
        let pivots = m.reduced_row_echelon_form(variable_count);
        let expected = Matrix::from([[1.0, 0.0, 3.0, 5.0], [0.0, 1.0, 2.0, 3.0]]);

        assert_eq!(pivots, vec![0, 1]);
        assert_eq!(
            m.unique_variable_value(0, variable_count, variable_count, &pivots),
            Some(3.0)
        );
        assert_eq!(
            m.unique_variable_value(0, variable_count, variable_count + 1, &pivots),
            Some(5.0)
        );
        assert_matrix_eq(&m, &expected);
        assert!(m.is_consistent(variable_count, 2));
    }

    #[test]
    fn rref_with_free_variables() {
        // x is uniquely determined, y and z are free
        let variable_count = 3;
        let mut m = Matrix::from([[1., 0., 0., 42.], [0., 1., 1., 10.]]);
        let pivots = m.reduced_row_echelon_form(variable_count);
        let expected = Matrix::from([[1.0, 0.0, 0.0, 42.0], [0.0, 1.0, 1.0, 10.0]]);

        assert_eq!(pivots, vec![0, 1]);
        assert_eq!(
            m.unique_variable_value(0, variable_count, variable_count, &pivots),
            Some(42.0)
        );
        assert_eq!(
            m.unique_variable_value(1, variable_count, variable_count, &pivots),
            None
        );
        assert_eq!(
            m.unique_variable_value(2, variable_count, variable_count, &pivots),
            None
        );
        assert_matrix_eq(&m, &expected);
        assert!(m.is_consistent(variable_count, 1));
    }

    #[test]
    fn rref_inconsistent_system() {
        // x + y = 3
        // 2x + 2y = 7
        let mut m = Matrix::from([[1.0, 1.0, 3.0], [2.0, 2.0, 7.0]]);
        let pivots = m.reduced_row_echelon_form(2);
        let expected = Matrix::from([[1.0, 1.0, 3.5], [0.0, 0.0, -0.5]]);

        assert_eq!(pivots, vec![0]);
        assert_matrix_eq(&m, &expected);
        assert!(!m.is_consistent(2, 1));
    }
}
