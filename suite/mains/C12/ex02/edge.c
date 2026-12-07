#include "ft_list.h"
#include <stdio.h>
#include <stdlib.h>
__attribute__((unused)) static t_list *mk(void *d, t_list *n){ t_list *p = malloc(sizeof(*p)); p->data = d; p->next = n; return p; }
__attribute__((unused)) static void fr(t_list *h){ while (h) { t_list *n = h->next; free(h); h = n; } }

int ft_list_size(t_list *begin);
int main(void){
    t_list *a = mk("a", 0);
    t_list *b = mk("a", mk("b", mk("c", 0)));
    printf("%d\n%d\n", ft_list_size(a), ft_list_size(b));
    fr(a); fr(b);
    return 0;
}
