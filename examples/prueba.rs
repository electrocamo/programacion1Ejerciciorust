use calculadorars::{desviacion_estandar, media, mediana, moda};

fn main() {
    let mut data: Vec<f64> = vec![1.1, 3.0, 5.6, 8.0, 12.4, 4.0, 3.2, 5.2, 8.0];

    println!("El promedio es: {}", media(&data));
    println!("La moda es: {}", moda(data.clone()));
    println!("La mediana es: {}", mediana(&mut data));
    println!(
        "La desviación estandar es: {}",
        desviacion_estandar(&mut data)
    );
}
