def add(a, b):
    return a + b

def subtract(a, b):
    return a - b

def multiply(a, b):
    return a * b

def divide(a, b):
    if b == 0:
        return "Erreur : Division par zéro!"
    return a / b

def calculator():
    print("Bienvenue dans la calculatrice !")
    print("Choisissez une opération :")
    print("1. Addition")
    print("2. Soustraction")
    print("3. Multiplication")
    print("4. Division")
    print("5. Quitter")
    
    while True:
        choice = input("Entrez votre choix (1/2/3/4/5) : ")
        
        if choice == '5':
            print("Au revoir !")
            break
        
        if choice in ['1', '2', '3', '4']:
            try:
                num1 = float(input("Entrez le premier nombre : "))
                num2 = float(input("Entrez le second nombre : "))
            except ValueError:
                print("Erreur : Veuillez entrer des nombres valides.")
                continue
            
            if choice == '1':
                print(f"Résultat : {num1} + {num2} = {add(num1, num2)}")
            elif choice == '2':
                print(f"Résultat : {num1} - {num2} = {subtract(num1, num2)}")
            elif choice == '3':
                print(f"Résultat : {num1} * {num2} = {multiply(num1, num2)}")
            elif choice == '4':
                print(f"Résultat : {num1} / {num2} = {divide(num1, num2)}")
        else:
            print("Erreur : Choix invalide. Veuillez réessayer.")
        
        print()

# Exécuter la calculatrice
calculator()
