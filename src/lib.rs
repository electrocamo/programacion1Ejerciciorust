// Media Function
pub fn media(valores: &[f64]) -> f64 {
    let mut suma = 0.0;
    for n in valores {
        suma += n;
    }
    suma / valores.len() as f64
}

// Mediana Function
pub fn mediana(valores: &mut [f64]) -> f64 {
    // we order de values
    valores.sort_by(|a, b| a.partial_cmp(b).unwrap());
    // we obtain the data size
    let len = valores.len();
    if len % 2 == 0 {
        // if the quantity is pair
        (valores[len / 2 - 1] + valores[len / 2]) / 2.0
    } else {
        // if quantity is unpair
        valores[len / 2]
    }
}

// Moda Function
pub fn moda(mut valores: Vec<f64>) -> f64 {
    valores.sort_by(|a, b| a.partial_cmp(b).unwrap());

    let mut moda = valores[0];
    let mut max_count = 1;
    let mut count = 1;

    for i in 1..valores.len() {
        if valores[i] == valores[i - 1] {
            count += 1;
            if count > max_count {
                max_count = count;
                moda = valores[i];
            }
        } else {
            count = 1;
        }
    }
    moda
}

pub fn desviacion_estandar(valores: &[f64]) -> f64 {
    let mu = media(valores);
    let mut suma = 0.0;
    for &x in valores {
        suma += (x - mu).powi(2);
    }
    let varianza = suma / valores.len() as f64;
    varianza.sqrt()
}
