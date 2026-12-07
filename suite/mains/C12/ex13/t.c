#include "ft_list.h"
#include <stdio.h>
#include <stdlib.h>
void ft_list_merge(t_list **a, t_list *b);
static t_list *mk(void *d, t_list *n){ t_list *p=malloc(sizeof(*p)); p->data=d; p->next=n; return p; }
int main(void){
    t_list *a = mk("a", 0);
    t_list *b = mk("b", mk("c", 0));
    ft_list_merge(&a, b);
    printf("%s %s %s\n", (char *)a->data, (char *)a->next->data, (char *)a->next->next->data);
    free(a->next->next); free(a->next); free(a);
    return 0;
}
