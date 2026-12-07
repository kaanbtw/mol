#include "ft_list.h"
#include <stdio.h>
#include <stdlib.h>
__attribute__((unused)) static t_list *mk(void *d, t_list *n){ t_list *p = malloc(sizeof(*p)); p->data = d; p->next = n; return p; }
__attribute__((unused)) static void fr(t_list *h){ while (h) { t_list *n = h->next; free(h); h = n; } }

t_list *ft_create_elem(void *data);
int main(void){
    t_list *a = ft_create_elem(0);
    t_list *b = ft_create_elem("z");
    printf("%d %d\n", a->data == 0, a->next == 0);
    printf("%s %d\n", (char *)b->data, b->next == 0);
    free(a); free(b);
    return 0;
}
