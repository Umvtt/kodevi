# Kaplumbağa ile renkli bir yıldız çizer. Bir pencere açılır;
# pencereyi kapatınca program biter.
import turtle

kalem = turtle.Turtle()
kalem.speed(0)
kalem.pensize(2)
renkler = ["red", "orange", "gold", "green", "blue", "purple"]

for adim in range(36):
    kalem.pencolor(renkler[adim % len(renkler)])
    kalem.forward(200)
    kalem.left(170)

kalem.hideturtle()
turtle.done()
